fn main() {
    println!("cargo:rerun-if-changed=web/assets.js");
    screenplay();
    font_glyphs();
    #[cfg(feature = "graphics")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && !cfg!(feature = "gizlet-os")
    {
        let source = "src/macos_background.m";
        println!("cargo:rerun-if-changed={source}");
        cc::Build::new()
            .file(source)
            .flag("-fobjc-arc")
            .compile("savanna_macos_background");
    }
    println!("cargo:rerun-if-env-changed=GIZLET_RAYLIB_LIB");
    if std::env::var_os("CARGO_FEATURE_GIZLET_OS").is_some() {
        let path = std::env::var("GIZLET_RAYLIB_LIB")
            .expect("Set GIZLET_RAYLIB_LIB to the ARM64 Runtime 1 raylib directory");
        println!("cargo:rustc-link-search=native={path}");
    }
}

fn font_glyphs() {
    use std::{collections::BTreeSet, fs, path::PathBuf};
    fn collect(path: &std::path::Path, text: &mut String) {
        println!("cargo:rerun-if-changed={}", path.display());
        if path.is_dir() {
            for entry in fs::read_dir(path).unwrap() {
                collect(&entry.unwrap().path(), text);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            text.push_str(&fs::read_to_string(path).unwrap());
        }
    }
    let mut text = String::new();
    collect(std::path::Path::new("src"), &mut text);
    for path in ["SCREENPLAY.zh.md", "SCREENPLAY.en.md", "build.rs"] {
        println!("cargo:rerun-if-changed={path}");
        text.push_str(&fs::read_to_string(path).unwrap());
    }
    let chars: BTreeSet<_> = (32..=126)
        .chain([183, 215, 8212])
        .chain(text.chars().filter(|&c| c >= '\u{2e80}').map(u32::from))
        .collect();
    println!("cargo:rerun-if-changed=assets/savanna-han.ttf");
    let bytes = fs::read("assets/savanna-han.ttf").unwrap();
    let font = ttf_parser::Face::parse(&bytes, 0).expect("Valid embedded UI font");
    let missing: String = chars
        .iter()
        .filter_map(|&c| char::from_u32(c))
        .filter(|&c| font.glyph_index(c).is_none())
        .collect();
    assert!(
        missing.is_empty(),
        "Embedded UI font is missing: {missing}. Run scripts/fonts.py with the font source directory."
    );
    fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("font_glyphs.rs"),
        format!("{:?}", chars.into_iter().collect::<Vec<_>>()),
    )
    .unwrap();
}

/// Compile the checked-in screenplay into the same tables used by the HUD,
/// illustrated pages and field subtitles.
fn screenplay() {
    use std::{fmt::Write, fs, path::PathBuf};
    println!("cargo:rerun-if-changed=SCREENPLAY.zh.md");
    println!("cargo:rerun-if-changed=SCREENPLAY.en.md");
    let source = fs::read_to_string("SCREENPLAY.zh.md")
        .unwrap()
        .replace("\r\n", "\n");
    let english_source = fs::read_to_string("SCREENPLAY.en.md")
        .unwrap()
        .replace("\r\n", "\n");
    let english: Vec<_> = english_source.split("\n### Chapter ").skip(1).collect();
    assert_eq!(english.len(), 24, "English chapter count");
    let chapters: Vec<_> = source.split("\n### 第 ").skip(1).take(24).collect();
    assert_eq!(chapters.len(), 24);
    let hints = [
        "L2 靠近瞪羚 · A 扑击 · X 收集、进食 · 回营",
        "接近水边 · 侧推摇杆 + B 练习闪避 · A 反击",
        "Y 留下气味 · 等塞娜饮水",
        "X 让出残肉 · 收集猎获 · 与塞娜回营",
        "L2 沿标记接近斑马 · Y 驱向塞娜 · A 扑击 · X 收集",
        "回营防卫 · B 侧闪 · A 反击 · Y 吼退重伤鬣狗",
        "沿爪印 L2 潜行 · X 接近纳拉 · 选择本能反应",
        "沿通路到彩绘岩 · 吼退追兵 · X 共享猎物",
        "L2 收低身体 · Y 向纳拉轻吼 · X 留出进食位置",
        "Y 宣示西坡 · X 查看边界",
        "前往珍珠浅滩饮水",
        "B 避开重击 · A 攻击侧身 · X 收集 · Y 宣示第二块领地",
        "西坡循血腥与雄狮气味 · X 查看尸体 · Y 留下气味",
        "跟随纳拉 · X 查看蹄印 · 到达观察位置",
        "到彩绘岩 · B 闪避 · A 反击 · Y 吼退荆棘三狮",
        "全群到裂石泉 · 驱散鬣狗 · X 一起饮水 · 离开近岸",
        "退到草边 · 等兽群饮水 · 猎取一只瞪羚",
        "选择共饮或独占 · 独自前往标记处 · Y 划界",
        "猎取标记的斑马 · X 收取猎获",
        "到标记处观察泉边",
        "到日辉草原寻找新鲜兽迹",
        "B 侧闪冲锋 · A 反击 · 留出侧闪空间",
        "沿通路跟随纳拉 · 落后时回到等候的同伴身边",
        "回营 · X 相聚 · 沿侧坡登上石顶",
    ];
    let mut output = String::from("pub const CHAPTERS: [Chapter; 24] = [\n");
    let mut scenes = Vec::new();
    let mut dialogues = Vec::new();
    for (chapter, section) in chapters.iter().enumerate() {
        let title = section.lines().next().unwrap().split_once('：').unwrap().1;
        let english_title = english[chapter]
            .lines()
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1;
        let english_hint = english[chapter]
            .lines()
            .find_map(|line| line.strip_prefix("Hint: "))
            .unwrap();
        assert!(
            english[chapter].starts_with(&format!("{}: ", chapter + 1)),
            "English chapter order"
        );
        assert!(!english_title.is_empty() && !english_hint.is_empty());
        assert!(
            !english[chapter]
                .chars()
                .any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)),
            "Chinese text in English chapter {}",
            chapter + 1
        );
        let field_value = |text: &str, prefix: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(prefix))
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| panic!("Missing {prefix} in chapter {}", chapter + 1))
                .to_string()
        };
        let goal = field_value(section, "目的：");
        let description = field_value(section, "缘由：");
        let english_goal = field_value(english[chapter], "Goal: ");
        let english_description = field_value(english[chapter], "Context: ");
        writeln!(output, "Chapter {{ title: Text({english_title:?}, {title:?}), goal: Text({english_goal:?}, {goal:?}), description: Text({english_description:?}, {description:?}), hint: Text({english_hint:?}, {hint:?}), xp: 30 }},", hint=hints[chapter]).unwrap();
        let field = section
            .split("【现场旁白】")
            .nth(1)
            .unwrap()
            .split("【演出】")
            .next()
            .unwrap();
        let mut gate = 0;
        let mut lines = Vec::new();
        for line in field.lines() {
            if line.contains("本能分支甲") {
                gate = 1;
            }
            if line.contains("本能分支乙") {
                gate = 2;
            }
            if line.contains("分支 A") || line.contains("共饮路线") || line.contains("共饮结语")
            {
                gate = 3;
            }
            if line.contains("分支 B") || line.contains("独占路线") || line.contains("独占结语")
            {
                gate = 4;
            }
            if line.starts_with("胜利后") {
                gate = 5;
            }
            if line.starts_with("防卫及时") {
                gate = 6;
            }
            if line.starts_with("防卫超时") {
                gate = 7;
            }
            if line.contains("汇合") || line.contains("共同收束") {
                gate = 0;
            }
            if let Some((label, words)) = line.split_once('：') {
                if let Some(anchor) = label.strip_prefix("旁白") {
                    let anchor = if anchor.is_empty() {
                        None
                    } else {
                        Some(
                            anchor
                                .strip_prefix('（')
                                .and_then(|s| s.strip_suffix("在场）"))
                                .expect("Narration presence cue"),
                        )
                    };
                    let gate = if line.contains("残肉守住了") {
                        6
                    } else if line.contains("鬣狗叼走残肉") {
                        7
                    } else {
                        gate
                    };
                    lines.push((anchor, words, gate));
                }
            }
        }
        let english_lines: Vec<_> = english[chapter]
            .split("[Field narration]\n")
            .nth(1)
            .unwrap()
            .split("[Pages]")
            .next()
            .unwrap()
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.split_once(": ").expect("English narration label"))
            .collect();
        assert_eq!(
            lines.len(),
            english_lines.len(),
            "Dialogue count in chapter {}",
            chapter + 1
        );
        let translated: Vec<_> = lines
            .into_iter()
            .zip(english_lines)
            .map(|((anchor, words, gate), (en_label, en_words))| {
                let expected = match anchor {
                    None => "Narrator",
                    Some("塞娜") => "Narrator (Sena present)",
                    Some("纳拉") => "Narrator (Nara present)",
                    Some("伊玛妮") => "Narrator (Imani present)",
                    Some("科拉") => "Narrator (Kora present)",
                    Some("赤岩之王") => "Narrator (Ridge King present)",
                    _ => panic!("Unknown narration presence cue: {anchor:?}"),
                };
                assert_eq!(
                    en_label,
                    expected,
                    "Dialogue order in chapter {}",
                    chapter + 1
                );
                assert!(!en_words.is_empty());
                (anchor, words, gate, en_words)
            })
            .collect();
        dialogues.push(translated);
        if let Some((_, pages)) = section.split_once("【插画剧情") {
            let pages = pages.split("【现场旁白】").next().unwrap();
            let mut lines = Vec::new();
            for page in pages.split("\n第 ").skip(1) {
                let body = page.split_once("页：").unwrap().1.trim();
                let paragraphs: Vec<_> = body
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .collect();
                // The reunion's two conditional pages are selected at runtime.
                let text = if chapter == 7 && lines.len() < 2 {
                    paragraphs
                        .iter()
                        .find(|l| !l.ends_with('：') && !l.starts_with("按第"))
                        .unwrap()
                        .to_string()
                } else {
                    paragraphs.join("")
                };
                lines.push(text);
            }
            assert_eq!(lines.len(), 4, "chapter {}", chapter + 1);
            let english_pages: Vec<_> = english[chapter]
                .split("[Pages]\n")
                .nth(1)
                .expect("English illustrated pages")
                .split("Page ")
                .skip(1)
                .enumerate()
                .map(|(i, page)| {
                    let (number, body) = page.split_once(":\n").unwrap();
                    assert_eq!(number, (i + 1).to_string(), "English page order");
                    let body = body.trim().to_string();
                    assert!(!body.is_empty());
                    body
                })
                .collect();
            assert_eq!(english_pages.len(), lines.len(), "Illustrated page count");
            scenes.push((
                chapter,
                title.to_string(),
                english_title,
                lines,
                english_pages,
            ));
        } else {
            assert!(
                !english[chapter].contains("[Pages]"),
                "Unexpected English illustrated pages"
            );
        }
    }
    output.push_str("];\npub const STORY_SCENES: [StoryScene; 15] = [\n");
    assert_eq!(scenes.len(), 15);
    // Keep published scene indices and save bits stable.
    scenes.sort_by_key(|scene| match scene.0 {
        10 => 14,
        11 => 24,
        19 => 25,
        chapter => chapter,
    });
    for (chapter, title, english_title, lines, english_pages) in &scenes {
        let id = match chapter {
            0 => 0,
            2 => 1,
            3 => 2,
            6 => 3,
            7 => 4,
            9 => 5,
            12 => 6,
            10 => 7,
            15 => 8,
            17 => 10,
            18 => 11,
            21 => 12,
            23 => 14,
            11 => 15,
            19 => 16,
            _ => unreachable!("Unknown illustrated chapter"),
        };
        let illustration = if *chapter == 9 {
            19
        } else if *chapter == 17 {
            20
        } else if *chapter == 11 {
            5
        } else {
            match id {
                8 => 11,
                9 => 8,
                10 => 9,
                11 => 10,
                16 => 18,
                _ => id,
            }
        };
        writeln!(output, "StoryScene {{ chapter: {chapter}, id: {id}, illustration: {illustration}, title: Text({english_title:?}, {title:?}), lines: &[").unwrap();
        for (line, english_line) in lines.iter().zip(english_pages) {
            writeln!(output, "Text({english_line:?}, {line:?}),").unwrap();
        }
        writeln!(output, "] }},").unwrap();
    }
    output.push_str("];\n");
    fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("screenplay.rs"),
        output,
    )
    .unwrap();
    let mut output = String::from("pub const DIALOGUES: &[Dialogue] = &[\n");
    for (chapter, lines) in dialogues.iter().enumerate() {
        let title = chapters[chapter]
            .lines()
            .next()
            .unwrap()
            .split_once('：')
            .unwrap()
            .1;
        let english_title = english[chapter]
            .lines()
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1;
        writeln!(
            output,
            "Dialogue {{ title: Text({english_title:?}, {title:?}), lines: &["
        )
        .unwrap();
        for (anchor, words, gate, english_words) in lines {
            writeln!(output, "Line {{ anchor: {anchor:?}, words: Text({english_words:?}, {words:?}), gate: {gate} }},").unwrap();
        }
        output.push_str("]},\n");
    }
    output.push_str("];\n");
    fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("dialogues.rs"),
        output,
    )
    .unwrap();
}
