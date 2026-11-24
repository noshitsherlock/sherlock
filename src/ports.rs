use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Listener {
    pub address: String,
    pub port: u16,
}
pub type PortMap = HashMap<u32, Vec<Listener>>;

pub fn parse_lsof(text: &str) -> PortMap {
    let mut result = PortMap::new();
    let mut pid = None;
    for line in text.lines() {
        if let Some(p) = line.strip_prefix('p') {
            pid = p.parse::<u32>().ok();
        } else if let (Some(p), Some(addr)) = (pid, line.strip_prefix('n'))
            && let Some(port) = addr.rsplit(':').next().and_then(|p| p.parse::<u16>().ok())
        {
            let list = result.entry(p).or_default();
            if !list.iter().any(|l| l.address == addr) {
                list.push(Listener {
                    address: addr.into(),
                    port,
                });
            }
        }
    }
    result
}

#[cfg(target_os = "macos")]
pub fn discover(pids: &HashSet<u32>) -> (PortMap, Vec<String>) {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    // Read concurrently so a machine with many listeners cannot fill the pipe and deadlock.
    let mut child = match Command::new("/usr/sbin/lsof")
        .args(["-nP", "-iTCP", "-sTCP:LISTEN", "-Fpn"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return (
                PortMap::new(),
                vec![format!("TCP discovery unavailable: {e}")],
            );
        }
    };
    let mut stdout = child.stdout.take().expect("piped stdout");
    let mut stderr = child.stderr.take().expect("piped stderr");
    let out = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stdout.read_to_string(&mut s);
        s
    });
    let err = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });
    let started = Instant::now();
    let mut warnings = Vec::new();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() && status.code() != Some(1) {
                    warnings.push(format!("TCP discovery incomplete: lsof exited {status}"));
                }
                break;
            }
            Err(e) => {
                warnings.push(format!("TCP discovery: {e}"));
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            _ => {}
        }
        if started.elapsed() > Duration::from_secs(5) {
            let _ = child.kill();
            let _ = child.wait();
            warnings
                .push("TCP discovery timed out after 5 seconds; results may be incomplete".into());
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let output = out.join().unwrap_or_default();
    let errors = err.join().unwrap_or_default();
    if !errors.trim().is_empty() {
        warnings.push(format!("lsof: {}", errors.trim()));
    }
    let mut ports = parse_lsof(&output);
    ports.retain(|pid, _| pids.contains(pid));
    (ports, warnings)
}

#[cfg(target_os = "linux")]
pub fn discover(pids: &HashSet<u32>) -> (PortMap, Vec<String>) {
    use std::fs;
    let mut sockets = HashMap::<String, Listener>::new();
    let mut warnings = Vec::new();
    for path in ["/proc/net/tcp", "/proc/net/tcp6"] {
        match fs::read_to_string(path) {
            Ok(text) => {
                for line in text.lines().skip(1) {
                    let fields: Vec<_> = line.split_whitespace().collect();
                    if fields.len() > 9
                        && fields[3] == "0A"
                        && let Some((host, port)) = fields[1].split_once(':')
                        && let Ok(port) = u16::from_str_radix(port, 16)
                    {
                        let address = linux_address(host).unwrap_or_else(|| host.to_owned());
                        sockets.insert(
                            fields[9].into(),
                            Listener {
                                address: format!("{address}:{port}"),
                                port,
                            },
                        );
                    }
                }
            }
            Err(e) => warnings.push(format!("Cannot read {path}: {e}")),
        }
    }
    let mut result = PortMap::new();
    for pid in pids {
        if let Ok(fds) = fs::read_dir(format!("/proc/{pid}/fd")) {
            for fd in fds.flatten() {
                if let Ok(target) = fs::read_link(fd.path()) {
                    let target = target.to_string_lossy();
                    if let Some(inode) = target
                        .strip_prefix("socket:[")
                        .and_then(|s| s.strip_suffix(']'))
                        && let Some(listener) = sockets.get(inode)
                    {
                        let list = result.entry(*pid).or_default();
                        if !list.iter().any(|l| l.address == listener.address) {
                            list.push(listener.clone());
                        }
                    }
                }
            }
        }
    }
    (result, warnings)
}
#[cfg(any(target_os = "linux", test))]
fn linux_address(host: &str) -> Option<String> {
    if host.len() == 8 {
        let bytes = u32::from_str_radix(host, 16).ok()?.to_ne_bytes();
        Some(std::net::Ipv4Addr::from(bytes).to_string())
    } else if host.len() == 32 {
        let mut bytes = [0u8; 16];
        for (i, chunk) in host.as_bytes().as_chunks::<8>().0.iter().enumerate() {
            bytes[i * 4..i * 4 + 4].copy_from_slice(
                &u32::from_str_radix(std::str::from_utf8(chunk).ok()?, 16)
                    .ok()?
                    .to_ne_bytes(),
            );
        }
        Some(format!("[{}]", std::net::Ipv6Addr::from(bytes)))
    } else {
        None
    }
}
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
compile_error!("NoShitSherlock currently supports macOS and Linux only");

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_ipv4_ipv6_and_multiple_sockets() {
        let p = parse_lsof("p101\nn127.0.0.1:3000\nn[::1]:3000\np102\nn*:5173\npbad\nn*:9999\n");
        assert_eq!(p.len(), 2);
        assert_eq!(p[&101].len(), 2);
        assert_eq!(p[&102][0].port, 5173);
    }
    #[test]
    fn linux_proc_addresses() {
        assert_eq!(linux_address("0100007F").as_deref(), Some("127.0.0.1"));
        assert_eq!(
            linux_address("00000000000000000000000001000000").as_deref(),
            Some("[::1]")
        );
        assert!(linux_address("bad").is_none());
    }
}
