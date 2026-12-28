use crate::{
    helpers::scheduler::{load_scheduler_file, save_scheduler_file},
    types::{
        enums::{antivirus::ScanType, DayOfTheWeek as Day, SchedulerInterval as Interval},
        structs::scheduler::{SchedulerEntry, SchedulerEvent},
    },
};
use specta::specta;
use std::{
    fs, io::Write, os::unix::fs::OpenOptionsExt, path::PathBuf, process::Command, sync::Mutex,
};
type R<T> = Result<T, String>;
static LOCK: Mutex<()> = Mutex::new(());
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn home() -> R<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or("HOME unavailable".into())
}
fn base() -> R<PathBuf> {
    Ok(home()?.join("Library/Application Support/com.arsentech.clamav-gui"))
}
fn config() -> R<PathBuf> {
    Ok(base()?.join("scheduler.json"))
}
fn logs() -> R<PathBuf> {
    Ok(base()?.join("logs/scheduler"))
}
fn domain() -> R<String> {
    let o = Command::new("/usr/bin/id")
        .arg("-u")
        .output()
        .map_err(err)?;
    let uid = String::from_utf8_lossy(&o.stdout)
        .trim()
        .parse::<u32>()
        .map_err(err)?;
    Ok(format!("gui/{uid}"))
}
fn ctl(args: &[&str]) -> R<()> {
    let o = Command::new("/bin/launchctl")
        .args(args)
        .output()
        .map_err(err)?;
    if o.status.success() {
        Ok(())
    } else {
        Err(format!(
            "launchctl {}: {}",
            args[0],
            String::from_utf8_lossy(&o.stderr)
        ))
    }
}
fn key(e: &SchedulerEntry) -> R<String> {
    let s = e.log_id.as_deref().ok_or("Missing job identifier")?;
    Ok(uuid::Uuid::parse_str(s).map_err(err)?.to_string())
}
fn label(k: &str) -> String {
    format!("com.arsentech.clamav-gui.scan.{k}")
}
fn agent(k: &str) -> R<PathBuf> {
    Ok(home()?
        .join("Library/LaunchAgents")
        .join(format!("{}.plist", label(k))))
}
fn xml(e: &SchedulerEntry, h: u32, m: u32) -> R<String> {
    let k = key(e)?;
    let extra = match e.interval {
        Interval::Daily => String::new(),
        Interval::Monthly => "<key>Day</key><integer>1</integer>".into(),
        Interval::Weekly => format!(
            "<key>Weekday</key><integer>{}</integer>",
            match e.days {
                Day::Mon => 1,
                Day::Tue => 2,
                Day::Wed => 3,
                Day::Thu => 4,
                Day::Fri => 5,
                Day::Sat => 6,
                Day::Sun => 0,
            }
        ),
    };
    let exe = std::env::current_exe()
        .map_err(err)?
        .to_str()
        .ok_or("Invalid executable path")?
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict><key>Label</key><string>{}</string>
<key>ProgramArguments</key><array><string>{exe}</string><string>--mac-scan-job</string><string>{k}</string></array>
<key>StartCalendarInterval</key><dict><key>Hour</key><integer>{h}</integer><key>Minute</key><integer>{m}</integer>{extra}</dict>
<key>ProcessType</key><string>Background</string><key>LowPriorityIO</key><true/>
</dict></plist>"#,
        label(&k)
    ))
}
#[tauri::command]
#[specta]
pub fn schedule_task(
    interval: Interval,
    days: Day,
    hours: u32,
    minutes: u32,
    scan_type: ScanType,
) -> Result<(), String> {
    let _guard = LOCK.lock().map_err(err)?;
    if hours > 23 || minutes > 59 || !matches!(scan_type, ScanType::Main | ScanType::Full) {
        return Err("Invalid schedule".into());
    }
    let file = config()?;
    let mut data = load_scheduler_file(&file)?;
    let time = format!("{hours:02}:{minutes:02}");
    let day = if interval == Interval::Weekly {
        days.as_str()
    } else {
        ""
    };
    let id = format!("{scan_type:?} · {interval:?} {day} {time}");
    if data.schedulers.iter().any(|e| e.id == id) {
        return Err("This scan is already scheduled".into());
    }
    let k = uuid::Uuid::new_v4().to_string();
    let e = SchedulerEntry {
        id,
        scan_type,
        interval,
        days,
        time,
        enabled: true,
        last_run: None,
        created_at: chrono::Utc::now().to_rfc3339(),
        log_id: Some(k.clone()),
    };
    let path = agent(&k)?;
    let domain = domain()?;
    let body = xml(&e, hours, minutes)?;
    fs::create_dir_all(path.parent().unwrap()).map_err(err)?;
    fs::create_dir_all(logs()?).map_err(err)?;
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&path)
        .map_err(err)?;
    data.schedulers.push(e);
    let result = out
        .write_all(body.as_bytes())
        .map_err(err)
        .and_then(|_| save_scheduler_file(&file, &data))
        .and_then(|_| ctl(&["bootstrap", &domain, path.to_str().ok_or("Invalid path")?]));
    if let Err(reason) = result {
        data.schedulers.pop();
        let _ = fs::remove_file(path);
        save_scheduler_file(&file, &data)?;
        return Err(reason);
    }
    Ok(())
}
#[tauri::command]
#[specta]
pub fn list_scheduler() -> Result<Vec<SchedulerEvent>, String> {
    load_scheduler_file(&config()?)?
        .schedulers
        .into_iter()
        .map(|e| {
            let k = key(&e)?;
            let last_run = fs::metadata(logs()?.join(format!("{k}.log")))
                .and_then(|m| m.modified())
                .ok()
                .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339());
            Ok(SchedulerEvent {
                id: e.id,
                interval: e.interval,
                scan_type: e.scan_type,
                days: e.days,
                time: e.time,
                last_run,
                log_id: e.log_id,
            })
        })
        .collect()
}
fn job(name: &str, remove: bool) -> R<()> {
    let _guard = LOCK.lock().map_err(err)?;
    let file = config()?;
    let mut data = load_scheduler_file(&file)?;
    let idx = data
        .schedulers
        .iter()
        .position(|e| e.id == name)
        .ok_or("Unknown job")?;
    let k = key(&data.schedulers[idx])?;
    let path = agent(&k)?;
    let target = format!("{}/{}", domain()?, label(&k));
    if !remove {
        return ctl(&["kickstart", &target]);
    }
    if ctl(&["print", &target]).is_ok() {
        ctl(&["bootout", &target])?
    }
    if path.exists() {
        fs::remove_file(path).map_err(err)?
    }
    data.schedulers.remove(idx);
    save_scheduler_file(&file, &data)
}
#[tauri::command]
#[specta]
pub fn remove_scheduled_task(task_name: String) -> Result<(), String> {
    job(&task_name, true)
}
#[tauri::command]
#[specta]
pub fn clear_scheduled_jobs() -> Result<(), String> {
    for e in list_scheduler()? {
        job(&e.id, true)?
    }
    Ok(())
}
#[tauri::command]
#[specta]
pub fn run_job_now(task_name: String) -> Result<(), String> {
    job(&task_name, false)
}
pub fn run(k: String) -> R<i32> {
    let e = load_scheduler_file(&config()?)?
        .schedulers
        .into_iter()
        .find(|e| e.enabled && key(e).ok().as_ref() == Some(&k))
        .ok_or("Unknown job")?;
    let dir = logs()?;
    fs::create_dir_all(&dir).map_err(err)?;
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .custom_flags(0x100)
        .open(dir.join(format!("{k}.log")))
        .map_err(err)?;
    writeln!(log, "\n{} {}", chrono::Local::now(), e.id).map_err(err)?;
    let run = |cmd: &mut Command| -> R<i32> {
        cmd.stdout(log.try_clone().map_err(err)?)
            .stderr(log.try_clone().map_err(err)?)
            .status()
            .map(|s| s.code().unwrap_or(2))
            .map_err(err)
    };
    let update = run(&mut Command::new("/opt/homebrew/bin/freshclam"));
    let mut scan = Command::new("/opt/homebrew/bin/clamscan");
    scan.args([
        "--recursive",
        "--infected",
        "--stdout",
        "--follow-dir-symlinks=0",
        "--follow-file-symlinks=0",
    ]);
    match e.scan_type {
        ScanType::Main => {
            for folder in [
                "Desktop",
                "Documents",
                "Downloads",
                "Music",
                "Pictures",
                "Movies",
                "Applications",
                "Library/LaunchAgents",
            ] {
                let p = home()?.join(folder);
                if p.is_dir() {
                    scan.arg(p);
                }
            }
            scan.args([
                "/Applications",
                "/Library/LaunchAgents",
                "/Library/LaunchDaemons",
            ]);
        }
        ScanType::Full => {
            scan.args(["--exclude-dir=^/(dev|Volumes|System/Volumes)(/|$)", "/"]);
        }
        _ => return Err("Invalid scan type".into()),
    }
    let result = run(&mut scan);
    writeln!(
        log,
        "{} freshclam={update:?} clamscan={result:?}",
        chrono::Local::now()
    )
    .map_err(err)?;
    result
}
