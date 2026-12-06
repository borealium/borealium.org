use crate::types::TtsVoice;

#[derive(Clone, Debug)]
pub struct TtsResourceConfig {
    pub documentation_url: &'static str,
    pub voices: Vec<TtsVoice>,
}

pub fn get_tts_config(resource_id: &str) -> Option<TtsResourceConfig> {
    let voice =
        |language: &str, name: &str, gender: &str, api_url: &str, sample_text: &str| TtsVoice {
            language: language.to_owned(),
            name: name.to_owned(),
            gender: gender.to_owned(),
            api_url: api_url.to_owned(),
            sample_text: sample_text.to_owned(),
        };

    let voices = match resource_id {
        "voice-se-female" => vec![voice(
            "se",
            "Biret",
            "female",
            "https://api-giellalt.uit.no/tts/se/biret",
            "Bures, mu namma lea Biret. Mun lean Divvuma davvisámi dahkujietna.",
        )],
        "voice-se-male" => vec![voice(
            "se",
            "Máhtte",
            "male",
            "https://api-giellalt.uit.no/tts/se/mahtte",
            "Bures, mu namma lea Máhtte.",
        )],
        "voice-smj-male" => vec![
            voice(
                "smj",
                "Nihkol",
                "male",
                "https://api-giellalt.uit.no/tts/smj/nihkol",
                "Buorre biejvve, mån lav Nihkol.",
            ),
            voice(
                "smj",
                "Ábmut",
                "male",
                "https://api-giellalt.uit.no/tts/smj/abmut",
                "Buorre biejvve, mån lav Ábmut.",
            ),
        ],
        "voice-smj-female" => vec![voice(
            "smj",
            "Siggá",
            "female",
            "https://api-giellalt.uit.no/tts/smj/sigga",
            "Buorre biejvve, mån lav Siggá.",
        )],
        "voice-sma-female" => vec![voice(
            "sma",
            "Aanna",
            "female",
            "https://api-giellalt.uit.no/tts/sma/aanna",
            "Buerie biejjie, mov nomme lea Aanna.",
        )],
        _ => return None,
    };

    Some(TtsResourceConfig {
        documentation_url: "/doc/tts/",
        voices,
    })
}
