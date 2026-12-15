use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TjaDescriptor {
    title: Option<String>,
    subtitle: Option<String>,
    pub wave: Option<String>,
    demostart: Option<f32>,
}

impl TjaDescriptor {
    fn blank() -> Self {
        TjaDescriptor {
            title: None,
            subtitle: None,
            wave: None,
            demostart: None,
        }
    }

    pub fn parse(input: &str) -> Self {
        let mut tja = TjaDescriptor::blank();

        for line in input.lines() {
            if let Some((key, value)) = line.split_once(":") {
                match key {
                    "TITLE" => tja.title = Some(value.into()),
                    "SUBTITLE" => tja.subtitle = Some(value.into()),
                    "WAVE" => tja.wave = Some(value.into()),
                    "DEMOSTART" => {
                        if let Ok(demostart) = value.parse() {
                            tja.demostart = Some(demostart);
                        }
                    }
                    _ => (),
                }
            }
        }

        tja
    }
}
