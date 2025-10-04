use chrono::{DateTime, Local, TimeZone};
use std::process::{Command, Stdio, exit};
use std::{env, thread, time};
use std::fs::copy;
use std::thread::{sleep, JoinHandle};
use mouse_rs::Mouse;

use std::io::{self, Read};

fn lock_keyboard() -> io::Result<()> {
    let current_dir = env::current_dir()?;
    let config_path = current_dir.join("config.kbd");
    let program_path = current_dir.join("kanata.exe");

    // Construct the PowerShell command with -WindowStyle Hidden
    let powershell_command = format!(
        "Start-Process -FilePath '{}' -ArgumentList '-c \"{}\"' -WindowStyle Hidden",
        program_path.display(),
        config_path.display()
    );

    // Execute the PowerShell command
    let mut child = Command::new("powershell")
        .arg("-Command")
        .arg(powershell_command)
        .stdout(Stdio::piped())
        .spawn()?;

    if let Some(mut stdout) = child.stdout.take() {
        let mut output = String::new();
        stdout.read_to_string(&mut output)?;
        println!("Output: {}", output);
    }

    let status = child.wait()?;
    println!("Child exited with status: {}", status);
    Ok(())
}


fn lock_mouse() -> std::io::Result<()> {
    let mouse = Mouse::new();
    // Get the primary screen dimensions
    // Calculate the center horizontally and the bottom of the screen.
    loop {
        mouse.move_to(99999, 99999).expect("Failed to move mouse");
    }
}

fn deploy_gandalf() -> std::io::Result<()> {
    // Name of the video file in the current directory
    let video_file = "Gandalf Europop Nod.mp4";

    // Get the current directory and join it with the video file name
    let current_dir = env::current_dir()?;
    let video_path = current_dir.join(video_file);

    // Convert the path to a string slice. This may fail if the path is not valid UTF-8.
    let video_path_str = video_path.to_str().expect("Invalid video path");

    // Path to Windows Media Player
    let player_path = r#"C:\Program Files\VideoLAN\VLC\vlc.exe"#;

    // Launch the video player with the video file in fullscreen mode
    let status = Command::new(player_path)
        .arg(video_path_str)
        .arg("--fullscreen")
        .arg("--video-on-top")
        .status()?;

    println!("Child exited with status: {}", status);
    Ok(())
}

fn set_speaker_volume(volume: f32) -> std::io::Result<()> {
    let current_dir = env::current_dir()?;
    let program_path = current_dir.join("nircmd.exe");

    let mut child = Command::new(program_path)
        .arg("setsysvolume")
        .arg(format!("{:?}", 65535.0 * volume / 100.0))
        .stdout(Stdio::piped())
        .spawn()?;

    if let Some(mut stdout) = child.stdout.take() {
        use std::io::Read;
        let mut output = String::new();
        stdout.read_to_string(&mut output)?;
        println!("output: {}", output);
    }

    let status = child.wait()?;
    println!("Child exited with status: {}", status);
    Ok(())
}

fn set_speaker_mute (mute: bool) -> std::io::Result<()> {
    let current_dir = env::current_dir()?;
    let program_path = current_dir.join("nircmd.exe");

    let mut child = Command::new(program_path)
        .arg("mutesysvolume")
        .arg(format!("{:?}", mute as u32))
        .stdout(Stdio::piped())
        .spawn()?;

    if let Some(mut stdout) = child.stdout.take() {
        use std::io::Read;
        let mut output = String::new();
        stdout.read_to_string(&mut output)?;
        println!("output: {}", output);
    }

    let status = child.wait()?;
    println!("Child exited with status: {}", status);
    Ok(())
}



fn get_target () -> DateTime<Local> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 7 && args.len() != 2 {
        eprintln!("Usage: {} <year> <month> <day> <hour> <minute> <second>", args[0]);
        exit(1);
    }

    if args[1] == "test" {
        return Local::now();
    }

    let year = args[1].parse::<i32>().expect("Invalid year");
    let month = args[2].parse::<u32>().expect("Invalid month");
    let day = args[3].parse::<u32>().expect("Invalid day");
    let hour = args[4].parse::<u32>().expect("Invalid hour");
    let minute = args[5].parse::<u32>().expect("Invalid minute");
    let second = args[6].parse::<u32>().expect("Invalid second");

    match Local.with_ymd_and_hms(year, month, day, hour, minute, second) {
        chrono::LocalResult::Single(dt) => dt,
        _ => {
            eprintln!("Invalid date or time provided.");
            exit(1);
        }
    }
}

fn deploy(time: DateTime<Local>) {

    // Keep the program alive until deployment
    let mut child = Command::new("MouseJiggler.exe")
        .arg("-j")
        .arg("-m")
        .arg("-z")
        .arg("-s")
        .arg("50")
        .spawn()
        .expect("Failed to start child process");

    loop {
        if Local::now() >= time {
            child.kill().expect("Failed to kill child process"); //Kill the mouse mover process
            copy_vlcrc(); //This is to prevent mouse clicks from closing VLC
            let (keyboard_handle, mouse_handle) = lock_input(); // Lock all input

            set_speaker_volume(100.0).expect("Unable to set volume"); // Turning up speakers for extra fun
            set_speaker_mute(false).expect("Unable to unmute speakers"); // Turning up speakers for extra fun

            // Deploy Gandalf
            let gandalf_handle = thread::spawn(|| {
                if let Err(e) = deploy_gandalf() {
                    eprintln!("Error in deploy_gandalf: {}", e);
                }
            });

            gandalf_handle.join().expect("Gandalf thread panicked");
            keyboard_handle.join().expect("Keyboard thread panicked");
            mouse_handle.join().expect("Mouse thread panicked");

            exit(0)
        }
    }
}

fn lock_input() -> (JoinHandle<()>, JoinHandle<()>) {
    let keyboard_handle = thread::spawn(|| {
        if let Err(e) = lock_keyboard() {
            eprintln!("Error in lock_keyboard: {}", e);
        }
    });

    let mouse_handle = thread::spawn(|| {
        if let Err(e) = lock_mouse() {
            eprintln!("Error in lock_keyboard: {}", e);
        }
    });


    (keyboard_handle, mouse_handle)
}

fn copy_vlcrc () {
    let current_dir = env::current_dir().expect("Failed to get current directory");
    let vlcrc_path = current_dir.join("vlcrc");
    let app_data_dir = dirs::data_dir().expect("Failed to locate AppData directory");
    let vlc_dir = app_data_dir.join("vlc");
    let vlcrc_dir = vlc_dir.join("vlcrc");

    copy(vlcrc_path, vlcrc_dir).expect("Failed to copy vlcrc");
}

fn main() {
    let time = get_target(); // Get the target time using args
    sleep(time::Duration::from_secs(30)); //Delay for additional actions

    deploy(time); //Deploying GANDALF

    // We shouldn't ever reach these
}