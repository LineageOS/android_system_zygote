// Copyright (C) 2025 The Android Open-Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::{
    io::{BufReader, Read},
    path::Path,
    process::{Command, Stdio},
    thread::sleep,
    time::Duration,
};

use anyhow::{Context, Result, bail};
use tempfile::tempdir;

use zygote_core::test::ZygoteBinaryPaths;
use zygote_sys as sys;

const SERVER_START_TIMEOUT: Duration = Duration::from_millis(250);

fn wait_for_server(socket_path: &Path) -> Result<()> {
    let socket_addr = sys::bound_socket_address(
        socket_path.to_str().unwrap(),
        libc::AF_UNIX as libc::sa_family_t,
    )?;
    let start_time = std::time::Instant::now();

    loop {
        if socket_path.exists() {
            let client_socket = sys::socket(libc::AF_UNIX, libc::SOCK_SEQPACKET, 0)?;
            let connect_result = sys::connect(client_socket, &socket_addr);
            sys::close(client_socket)?;

            if connect_result.is_ok() {
                return Ok(());
            }
        }

        if start_time.elapsed() > SERVER_START_TIMEOUT {
            bail!("Timed out waiting for server to start");
        } else {
            sleep(Duration::from_millis(10));
        }
    }
}

/// Verify that the server correctly responds to IdentityQuery and Stats messages.
#[test]
fn queries() -> Result<()> {
    let socket_dir = tempdir()?;
    let socket_path = socket_dir.path().join("socket");

    let zygote_paths = ZygoteBinaryPaths::new()?;

    let mut server_process = Command::new(&zygote_paths.zygote_next)
        .args(["-v", "DEBUG"])
        .args(["--name", "zygote-server"])
        .args(["--socket", socket_path.to_str().unwrap()])
        .args(["--species", zygote_paths.libzygote_species_libapp.to_str().unwrap()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    wait_for_server(&socket_path)?;

    let server_stderr_handle =
        server_process.stderr.take().context("Failed to get zygote STDERR")?;

    let identity_query_output =
        Command::new(&zygote_paths.zygote_cli).arg(&socket_path).arg("IdentityQuery").output()?;
    assert!(
        identity_query_output.status.success(),
        "{}",
        String::from_utf8_lossy(&identity_query_output.stderr)
    );

    let stat_output =
        Command::new(&zygote_paths.zygote_cli).arg(&socket_path).arg("Stat").output()?;
    assert!(stat_output.status.success(), "{}", String::from_utf8_lossy(&stat_output.stderr));

    let exit_output =
        Command::new(&zygote_paths.zygote_cli).arg(&socket_path).arg("Exit").output()?;
    assert!(exit_output.status.success(), "{}", String::from_utf8_lossy(&exit_output.stderr));

    let zygote_status = server_process.wait()?;
    assert!(zygote_status.success());

    let mut server_stderr = String::new();
    BufReader::new(server_stderr_handle).read_to_string(&mut server_stderr)?;

    assert!(server_stderr.contains(": IdentityQuery"), "{}", server_stderr);
    assert!(server_stderr.contains(": Stat"), "{}", server_stderr);
    assert!(server_stderr.contains(": Exit"), "{}", server_stderr);

    Ok(())
}

/// Verify that the server can spawn `lib-app` processes.
#[test]
fn spawn_lib_app() -> Result<()> {
    let socket_dir = tempdir()?;
    let socket_path = socket_dir.path().join("socket");

    let zygote_paths = ZygoteBinaryPaths::new()?;

    let mut server_process = Command::new(&zygote_paths.zygote_next)
        .args(["-v", "DEBUG"])
        .args(["--name", "zygote-server"])
        .args(["--socket", socket_path.to_str().unwrap()])
        .args(["--species", zygote_paths.libzygote_species_libapp.to_str().unwrap()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    wait_for_server(&socket_path)?;

    let server_stdout_handle =
        server_process.stdout.take().context("Failed to get zygote STDOUT")?;
    let server_stderr_handle =
        server_process.stderr.take().context("Failed to get zygote STDERR")?;

    let spawn_cmd_output = Command::new(&zygote_paths.zygote_cli)
        .args(["-v", "DEBUG"])
        .arg(&socket_path)
        .args(["Spawn", "LibApp"])
        .arg(&zygote_paths.libmemmark)
        .args(["--", "--foo", "--bar"])
        .output()?;
    assert!(spawn_cmd_output.status.success(), "{}", String::from_utf8(spawn_cmd_output.stderr)?);

    let exit_cmd_output =
        Command::new(&zygote_paths.zygote_cli).arg(&socket_path).arg("Exit").output()?;
    assert!(
        exit_cmd_output.status.success(),
        "{}",
        String::from_utf8_lossy(&exit_cmd_output.stderr)
    );

    let server_status = server_process.wait()?;
    assert!(server_status.success());

    let mut server_stderr = String::new();
    BufReader::new(server_stderr_handle).read_to_string(&mut server_stderr)?;
    assert!(server_stderr.contains("Successfully loaded shared library"));

    let mut server_stdout = String::new();
    BufReader::new(server_stdout_handle).read_to_string(&mut server_stdout)?;
    assert!(server_stdout.contains("Hello from MemMark!"));
    assert!(server_stdout.contains(r#"Arguments: ["--foo", "--bar"]"#));

    Ok(())
}

#[test]
fn launch() -> Result<()> {
    let zygote_paths = ZygoteBinaryPaths::new()?;

    let zygote_launch_output = Command::new(&zygote_paths.zygote_launch)
        .args(["-v", "DEBUG"])
        .arg(zygote_paths.libzygote_species_libapp)
        .args(["LibApp", zygote_paths.libmemmark.to_str().unwrap()])
        .args(["--", "--foo", "--bar"])
        .output()?;

    let stdout = String::from_utf8_lossy(&zygote_launch_output.stdout);
    let stderr = String::from_utf8_lossy(&zygote_launch_output.stderr);

    assert!(zygote_launch_output.status.success(), "{}", stderr);

    assert!(stderr.contains("Successfully loaded shared library"), "{}", stderr);

    assert!(stdout.contains("Hello from MemMark!"), "{}", stdout);
    assert!(stdout.contains(r#"Arguments: ["--foo", "--bar"]"#), "{}", stdout);

    Ok(())
}
