use serde::{Deserialize, Serialize};

fn sanitise(input: &str) -> String {
    input.replace('\t', " ").replace('\n', " ")
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TjaDescriptor {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub wave: Option<String>,
    pub demostart: Option<f32>,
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
        let input = input.strip_prefix("\u{FEFF}").unwrap_or(input);

        let mut tja = TjaDescriptor::blank();

        for line in input.lines() {
            if let Some((key, value)) = line.split_once(":") {
                let key = key.trim().to_lowercase();
                let value = value.trim();
                match key.as_str() {
                    "title" => tja.title = Some(value.into()),
                    "subtitle" => tja.subtitle = Some(value.into()),
                    "wave" => tja.wave = Some(value.into()),
                    "demostart" => {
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

    pub fn csv_serialise(&self) -> String{
        format!("{}\t{}\t", 
            sanitise(self.title.as_ref().unwrap_or(&"<No Title>".to_string())),
            sanitise(self.subtitle.as_ref().unwrap_or(&"<No Subtitle>".to_string())),
        )
    }
}
