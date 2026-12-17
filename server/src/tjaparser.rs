use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum CourseType{
    Easy,
    Normal,
    Hard,
    Oni,
    Ura,
}

impl CourseType{
    fn from_str(input: &str) -> Option<Self>{
        match input.to_lowercase().as_str(){
            "1" | "easy" => Some(CourseType::Easy),
            "2" | "normal" => Some(CourseType::Normal),
            "3" | "hard" => Some(CourseType::Hard),
            "4" | "oni" => Some(CourseType::Oni),
            "5" | "ura"|"edit" => Some(CourseType::Ura),
            _ => None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Course {
    pub(crate) difficulty: CourseType,
    pub(crate) level: i32,
    pub notes_per_second: f32,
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
    pub courses: Vec<Course>,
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
            courses: Vec::new()
        }
    }

    // The note parsing here is rudimentary (ignores splits, and probably a bunch of other issuse)
    pub fn parse(input: &str) -> Self {
        let input = input.strip_prefix("\u{FEFF}").unwrap_or(input);
        let mut input = input.lines();

        let mut tja = TjaDescriptor::blank();

        let mut difficulty = None;
        let mut level: Option<i32> = None;

        while let Some(line) = input.next(){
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
                    "course" => difficulty = CourseType::from_str(value),
                    "level" => level = value.parse().ok(),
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
            }else{
                if line == "#START"{
                    // Try parsing a course

                    // Skip parsing if we don't have these
                    if let Some(mut bpm) = tja.bpm && level.is_some() && difficulty.is_some(){
                        let mut notes_total = 0;
                        let mut time = 0.0;
                        let mut measure = 1.0;
                        for line in input.by_ref(){
                            if line.starts_with("//"){
                                continue;
                            }
                            if line.starts_with("#"){
                                if line == "#END"{
                                    // Save course
                                    tja.courses.push(Course{
                                        difficulty: difficulty.clone().unwrap(),
                                        level: level.unwrap(),
                                        notes_per_second: if time != 0.0 {notes_total as f32 / time}else{0.0},
                                    });
                                    break;
                                }
                                if let Some((a,b)) = line.split_once(" "){
                                    if a == "#BPMCHANGE"{
                                        if let Ok(new_bpm) = b.parse(){
                                            bpm = new_bpm;
                                        }
                                    }else if a == "#MEASURE"{
                                        let mut split = b.split("/");
                                        if let (Some(num), Some(denom)) = (split.next(), split.next())
                                            && let (Ok(num), Ok(denom)) = (num.parse::<f32>(), denom.parse::<f32>()){
                                                measure = num / denom;
                                            }
                                    }
                                }
                            }else{
                                for char in line.chars(){
                                    match char{
                                        '1'..='4' => {
                                            notes_total += 1;
                                        }
                                        ',' => {
                                            // Close-enough approximation, doesn't account for mid-measure changes
                                            time += 60.0 / bpm * measure * 4.;
                                        }
                                        '/' => { // Comment
                                            break;
                                        }
                                        _ => {
                                        }
                                    }
                                }
                            }
                        }
                    }
                    // And reset once done, regardless of success
                    difficulty = None;
                    level = None;
                }
            }
        }

        tja
    }
}
