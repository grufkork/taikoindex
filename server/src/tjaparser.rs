use serde::{Deserialize, Serialize};

fn sanitise(input: &str) -> String {
    input.replace('\t', " ").replace('\n', " ")
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TjaDescriptor {
    pub title: Option<String>,
    pub titleen: Option<String>,
    pub titleja: Option<String>,
    pub subtitle: Option<String>,
    pub subtitleen: Option<String>,
    pub subtitleja: Option<String>,
    pub maker: Option<String>,

    pub wave: Option<String>,
    pub demostart: Option<f32>,
    pub bpm: Option<f32>,
}

impl TjaDescriptor {
    fn blank() -> Self {
        TjaDescriptor {
            title: None,
            titleen: None,
            titleja: None,
            subtitle: None,
            subtitleen: None,
            subtitleja: None,
            maker: None,
            wave: None,
            demostart: None,
            bpm: None,
        }
    }

    pub fn parse(input: &str) -> Self {
        let input = input.strip_prefix("\u{FEFF}").unwrap_or(input);

        let mut tja = TjaDescriptor::blank();

        for line in input.lines() {
            if let Some((key, value)) = line.split_once(":") {
                let key = key.trim().to_lowercase();
                let value = value.trim();
                match key.as_str() {
                    "title" => tja.title = Some(value.into()),
                    "titleen" => tja.titleen = Some(value.into()),
                    "titleja" => tja.titleja = Some(value.into()),
                    "subtitle" => tja.subtitle = Some(value.into()),
                    "subtitleen" => tja.subtitleen = Some(value.into()),
                    "subtitleja" => tja.subtitleja = Some(value.into()),
                    "maker" => tja.maker = Some(value.into()),
                    "wave" => tja.wave = Some(value.into()),
                    "demostart" => {
                        if let Ok(demostart) = value.parse() {
                            tja.demostart = Some(demostart);
                        }
                    }
                    "bpm" => {
                        if let Ok(bpm) = value.parse() {
                            tja.bpm = Some(bpm);
                        }
                    }
                    _ => (),
                }
            }
        }

        tja
    }
}
