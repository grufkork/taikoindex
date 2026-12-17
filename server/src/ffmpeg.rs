// Approx 300 MB / 1000 songs
use tokio::{fs::{self, File}, io::AsyncWriteExt, process::Command};
use crate::{print_stdout_stderr, WAVE_PREVIEW_DIR};


const MAX_AUDIO_SIZE: u64 = 20 * 1024 * 1024;

pub async fn download_audio(url: &str, path: &str) -> Result<(), String>{
    let client = reqwest::Client::builder()
        .user_agent("taikoindex")
        .build().unwrap();

    let mut res = client.get(url).send().await.map_err(|e| format!("Failed to download audio: {e}"))?;
    let mut file = File::create(&path).await.unwrap();
    let mut bytecount: u64 = 0;

    while let Some(chunk) = res.chunk().await.map_err(|e| e.to_string())?{
        bytecount += chunk.len() as u64;
        if bytecount > MAX_AUDIO_SIZE {
            drop(file);
            let _ = fs::remove_file(&path).await;
            return Err(format!("Audio file {url} too large: {bytecount} bytes"));
        }
        file.write_all(&chunk).await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub async fn transcode(hash: &str, offset: f32) -> Result<(), ()> {

    let output = Command::new("ffmpeg")
        .args(["-hide_banner", "-nostdin", "-xerror"])
        //-timelimit 15
        .args(["-max_alloc", &(32*1024*1024).to_string()])
        .args(["-protocol_whitelist", "file"])
        .args(["-format_whitelist", "ogg,mp3,wav,flac"])
        .args(["-codec_whitelist", "vorbis,opus,mp3,mp3float,aac,flac,pcm_s16le,pcm_s24le,pcm_s32le,mjpeg,png"])
        .args(["-max_streams", "4"])
        .args(["-err_detect", "explode"])
        .args(["-vn", "-sn", "-dn"])

        .args(["-ss", &offset.to_string()])
        .args(["-t", "30"])

        .args(["-i", &format!("./data/tmp/audio/{hash}.audio")])
        .args(["-af", "afade=t=in:st=0:d=0.1,afade=t=out:st=29.9:d=0.1:curve=qsin"])
        .args(["-fs", "1M"]) // 30s*128kbps ~= 0.5M
        .args(["-map", "0:a:0"])
        .args(["-c:a:0", "libopus"])
        .args(["-b:a:0", "96k"])
        .args(["-map_metadata", "-1"])
        .arg(format!("{WAVE_PREVIEW_DIR}/{hash}.ogg",))
        //-af "afade=t=in:st=0:d=0.25,afade=t=out:st=19.5:d=0.5"

        .output()
        .await
        .unwrap();


    if !output.status.success() {
        println!("Transcode failed");
        print_stdout_stderr(&output);
        return Err(());
    }
    Ok(())
}
