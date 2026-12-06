use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct LanguageData {
    pub autonym: &'static str,
    pub regions: &'static [&'static str],
    pub coordinates: Option<[f64; 2]>,
    pub label_position: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub struct LanguagesData {
    pub regions: BTreeMap<&'static str, BTreeMap<&'static str, &'static str>>,
    pub languages: BTreeMap<&'static str, LanguageData>,
    pub fallbacks: BTreeMap<&'static str, &'static [&'static str]>,
    pub ui_only: &'static [&'static str],
    pub website_languages: &'static [&'static str],
    pub hidden: &'static [&'static str],
}

pub fn languages_data() -> &'static LanguagesData {
    static DATA: OnceLock<LanguagesData> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut regions = BTreeMap::new();
        regions.insert("NO", BTreeMap::from([("en", "Norway"), ("nb", "Norge")]));
        regions.insert(
            "SE",
            BTreeMap::from([("en", "Sweden"), ("nb", "Sverige"), ("se", "Ruoŧŧa")]),
        );

        let mut languages = BTreeMap::new();
        let mut insert = |tag: &'static str,
                          autonym: &'static str,
                          reg: &'static [&'static str],
                          coords: Option<[f64; 2]>,
                          pos: Option<&'static str>| {
            languages.insert(
                tag,
                LanguageData {
                    autonym,
                    regions: reg,
                    coordinates: coords,
                    label_position: pos,
                },
            );
        };

        insert("da", "Dansk", &[], None, None);
        insert(
            "se",
            "Davvisámegiella",
            &[],
            Some([22.5, 69.0]),
            Some("left"),
        );
        insert("en", "English", &[], None, None);
        insert("fo", "Føroyskt", &[], Some([-1.0, 60.0]), Some("bottom"));
        insert("is", "Íslenska", &[], Some([-3.0, 63.5]), Some("right"));
        insert(
            "smj",
            "Julevsámegiella",
            &["NO", "SE"],
            Some([18.0, 67.0]),
            Some("left"),
        );
        insert("kl", "Kalaallisut", &[], Some([-2.0, 69.7]), Some("right"));
        insert(
            "krl",
            "Karjalan kieli",
            &[],
            Some([30.0, 64.0]),
            Some("bottom"),
        );
        insert(
            "fkv",
            "Kväänin kieli",
            &[],
            Some([23.75, 70.0]),
            Some("top"),
        );
        insert("fit", "Meänkieli", &[], Some([23.0, 66.9]), Some("right"));
        insert("nb", "Norsk, bokmål", &[], None, None);
        insert("nn", "Norsk, nynorsk", &[], None, None);
        insert("rmn", "Romani", &[], Some([17.0, 59.8]), Some("right"));
        insert(
            "sjd",
            "Кӣллт са̄мь кӣлл",
            &[],
            Some([35.5, 67.15]),
            Some("bottom"),
        );
        insert(
            "sje",
            "Bidumsámegiella",
            &[],
            Some([16.9, 65.8]),
            Some("right"),
        );
        insert(
            "sju",
            "Ubmejesámiengiälla",
            &[],
            Some([15.8, 65.09]),
            Some("left"),
        );
        insert("smn", "Anarâškielâ", &[], Some([27.0, 69.0]), Some("right"));
        insert(
            "sms",
            "Nuõrttsääʹmǩiõll",
            &[],
            Some([28.0, 68.0]),
            Some("left"),
        );
        insert("fi", "Suomi", &[], None, None);
        insert("sv", "Svenska", &[], None, None);
        insert(
            "sma",
            "Åarjelsaemien gïele",
            &["NO", "SE"],
            Some([13.0, 64.0]),
            Some("right"),
        );
        insert("ru", "Русский", &[], None, None);
        insert("yi", "אידיש", &[], Some([14.5, 58.0]), Some("bottom"));

        let fallbacks = BTreeMap::from([
            ("se", &["nb", "en"][..]),
            ("sma-NO", &["sma", "nb", "nn", "sv", "en"][..]),
            ("sma-SE", &["sma", "sv", "nb", "en"][..]),
            ("sms", &["fi", "en"][..]),
            ("smn", &["fi", "en"][..]),
            ("sjd", &["ru", "en"][..]),
            ("sje", &["sv", "nb", "en"][..]),
            ("sju", &["sv", "nb", "en"][..]),
            ("fkv", &["nb", "nn", "en"][..]),
            ("fit", &["sv", "en"][..]),
            ("smj-SE", &["smj", "sv", "nb", "en"][..]),
            ("smj-NO", &["smj", "nb", "nn", "sv", "en"][..]),
            ("nb", &["nn", "da", "sv", "en"][..]),
            ("nn", &["nb", "sv", "da", "en"][..]),
            ("fo", &["da", "en"][..]),
            ("kl", &["da", "en"][..]),
            ("rmn", &["sv", "en"][..]),
            ("rom", &["sv", "en"][..]),
            ("ru", &["en"][..]),
            ("yi", &["sv", "en"][..]),
        ]);

        LanguagesData {
            regions,
            languages,
            fallbacks,
            ui_only: &["da", "en", "fi", "nb", "nn", "ru", "sv"],
            website_languages: &[
                "da", "en", "fi", "fit", "fo", "is", "kl", "nb", "nn", "ru", "se", "sma", "smj",
                "sms", "sv", "yi",
            ],
            hidden: &["yi"],
        }
    })
}

pub fn all_language_variants() -> Vec<String> {
    let data = languages_data();
    let mut out = Vec::new();
    for &lang in data.website_languages {
        if let Some(info) = data.languages.get(lang)
            && !info.regions.is_empty()
        {
            for &region in info.regions {
                out.push(format!("{lang}-{}", region.to_ascii_lowercase()));
            }
        } else {
            out.push(lang.to_owned());
        }
    }
    out
}
