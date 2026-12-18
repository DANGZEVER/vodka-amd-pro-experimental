//! Release guard for v0.7.2 (eeb86ae). Run after building larp with the release DXC.
//! Set VODKA_SHADER_REPLACE_DIR to check a staged package instead of the build tree.
//! Before building, use `-- --skip shipped_replacements` to check just the source invariants.
//! A new executable still changes the manifest identity. These checks guard the
//! formats and key inputs, not actual driver acceptance or a warm launch.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

include!("../src/retired_shaders.rs");

const SHADER: &str = include_str!("../src/shader_cache.rs");
const MANIFEST: &str = include_str!("../src/pipeline/manifest.rs");
const BLOBS: &str = include_str!("../src/pipeline/blobs.rs");
const CREATED: &str = include_str!("../src/pipeline/created.rs");
const SAMPLERS: &str = include_str!("../src/pipeline/samplers.rs");
const MAKE: &str = include_str!("../src/pipeline/make.rs");
const HOST: &str = include_str!("../src/pipeline/host.rs");

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
}

#[test]
fn disk_formats() {
    for (source, declaration) in [
        (SHADER, r#"const MAGIC: &[u8; 4] = b"VSH5";"#),
        (SHADER, "CacheKey::for_version(id, 2, &input)"),
        (
            MANIFEST,
            r#"const FILE_PREFIX: &str = "warm-manifest-v2-";"#,
        ),
        (MANIFEST, r#"const MAGIC: &[u8; 8] = b"VICMAN02";"#),
        (MANIFEST, r#"const VERSION: &[u8] = b"warm-manifest-v2";"#),
        (MANIFEST, "const IDENTITY: usize = 32;"),
        (MANIFEST, "const HEADER: usize = MAGIC.len() + IDENTITY;"),
        (MANIFEST, "const RECORD: usize = 32;"),
        (BLOBS, r#"const TAG: &[u8; 8] = b"VICBLOB1";"#),
        (BLOBS, "const HEADER: usize = 8 + 8 + 16;"),
        (CREATED, r#"const TAG: &[u8; 8] = b"VICPSOS1";"#),
        (CREATED, r#"const SHADERS_TAG: &[u8; 8] = b"VICPSHD1";"#),
        (
            CREATED,
            r#"const STAGES: [&str; 8] = ["vertex", "pixel", "domain", "hull", "geometry", "compute", "amplification", "mesh"];"#,
        ),
        (SAMPLERS, "const GENERATION: u32 = 1;"),
        (
            HOST,
            "Version: windows::Win32::Graphics::Direct3D12::D3D_ROOT_SIGNATURE_VERSION_1_1,",
        ),
    ] {
        assert!(
            source.lines().any(|line| line.trim() == declaration),
            "changed v0.7.2 declaration: {declaration}"
        );
    }
    let key = larp_pipeline::CacheKey::for_version("shader.dxil", 2, b"v072");
    assert_eq!(
        key.to_hex(),
        "0c0ea0fe3bb6cd93cb1ae92edfbc83b044a9e31106b0912894c3b327ae465a83"
    );
}

// Conservative source snapshots. Normalize checkout line endings and frame
// inputs separately so moving bytes from one input to the next is visible.
fn pin(label: &str, inputs: impl IntoIterator<Item = impl AsRef<str>>, expected: &str) {
    let mut hash = blake3::Hasher::new();
    for input in inputs {
        let text = input.as_ref().replace("\r\n", "\n");
        hash.update(&(text.len() as u64).to_le_bytes());
        hash.update(text.as_bytes());
    }
    let actual = hash.finalize().to_hex();
    assert_eq!(actual.as_str(), expected, "{label} source pin changed");
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            paths.extend(files(&entry.path()));
        } else {
            paths.push(entry.path());
        }
    }
    paths.sort();
    paths
}

#[test]
fn translation_inputs() {
    // build() hashes both the translator and shader_cache.rs itself.
    pin(
        "translator",
        larp_shader::sources().iter().copied().chain([SHADER]),
        "8d1860be71fff1816f43d5ab5091695a706ffff62cccd33d1af618f4f23b75be",
    );
    // Per-program rules are deliberately excluded from sources().
    let src = repo().join("crates/larp-shader/src/emit");
    let rules = files(&src.join("by_hash"))
        .into_iter()
        .filter(|path| {
            path.extension().is_some_and(|e| e == "rs")
                && !path.ends_with("reflection_tests.rs")
                && !path.ends_with("sun_tile_tests.rs")
        })
        .chain([src.join("sites/table.rs")])
        .map(|path| fs::read_to_string(path).unwrap());
    pin(
        "per-program rules",
        rules,
        "898772a691410a2ce5cb5b6f1a71c9db34112bf012cab12c413baccec665b071",
    );
}

// The private key builders have no single version number. Limit the snapshots
// to the relevant sections so e.g. changing the worker queue stays possible.
fn section<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
    let from = source
        .find(start)
        .unwrap_or_else(|| panic!("missing {start}"));
    source[from..]
        .split_once(end)
        .unwrap_or_else(|| panic!("missing {end} after {start}"))
        .0
        .trim_end_matches('\r')
}

#[test]
fn pipeline_keys() {
    pin(
        "warm identity",
        [
            section(MANIFEST, "impl Parts {", "fn exe_hash()"),
            section(
                include_str!("../src/shader_replace.rs"),
                "pub(crate) fn identity()",
                "fn folder()",
            ),
        ],
        "159820eaf15639f4ea4dfe516ba2e0de7b13000b628c250ab2c9b10a16fb04be",
    );
    pin(
        "pipeline keys",
        [
            section(MAKE, "pub(crate) fn key_of", "\n}"),
            section(MAKE, "fn quad_key(", "\n}"),
            section(BLOBS, "pub(crate) fn name(", "\n}"),
            section(BLOBS, "fn path_of(", "\n}"),
            section(CREATED, "const FILE:", "const STAGES:").trim(),
            section(HOST, "pub(crate) fn describe(", "#[cfg(test)]"),
        ],
        "3f88bd2a41c58cf2603f4537b4f6b412052103f0639891dc9adc1b25206f0fc0",
    );
    // Stage selection, shared SRVs and descriptor flags affect the serialized
    // root even before the first root parameter is pushed. Start at fn build(
    // because HostPipeline::new intentionally routes only the two NVIDIA
    // sun-tile compute shaders to lean=true without altering fn build or any
    // other pipeline's root signature or blob key.
    pin(
        "root signature and blob inputs",
        [
            section(HOST, "const RECTANGLES:", "pub(crate) struct Stage"),
            section(HOST, "pub(crate) fn table_srv_range_flags(", "\n}"),
            section(HOST, "fn build(", "let make = |desc:"),
            section(HOST, "fn code_bytes", "\n#[cfg(test)]"),
        ],
        "166e4234f6dee1ad79e7d08bcb762b7b6fb540ba45a82ca0430f1d6720b3ec29",
    );
    // Include the conversion both to and from sampler words, as well as
    // the ordered table and the places appended to the serialized root.
    pin(
        "static sampler encoding",
        [section(SAMPLERS, "type Words =", "\n#[cfg(test)]")],
        "f99588b336a0e6b8f8b66db2048ef456994e962af844fb600fd60c07dd059fa1",
    );
    // Identical keys still miss if the host bucket or payload format moves.
    pin(
        "pipeline blob directory and payload",
        [
            section(
                BLOBS,
                "pub fn use_pipeline_cache(",
                "pub(crate) fn save_created(",
            ),
            section(BLOBS, "const TAG:", "fn hex_pair("),
        ],
        "5fd62137430a8b0d9804e5d61106493350da9db0e39b9e329d18a59fd6d8c074",
    );
}

#[test]
fn replacement_inputs() {
    // A stale build tree must not hide a source edit, addition or removal.
    let dir = repo().join("shaders/replace");
    let sources = files(&dir)
        .into_iter()
        .filter(|path| path.extension().is_some_and(|e| e != "md"))
        .flat_map(|path| {
            [
                path.strip_prefix(&dir)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .replace('\\', "/"),
                fs::read_to_string(path).unwrap(),
            ]
        });
    let build = include_str!("../../../apps/larp/build.rs");
    pin(
        "replacement sources and compiler options",
        sources.chain([
            section(build, "const STAGES:", "fn modified(").to_owned(),
            section(build, "fn compile(", "fn stage_replacements(").to_owned(),
            section(build, "fn replacements()", "compile_pending(jobs,").to_owned(),
        ]),
        "2bdc31ad610f1b1252d46d5e030d7621a26129037e6a9c9a7736866b106a529d",
    );
}

#[test]
fn shipped_replacements() {
    let package = std::env::var_os("VODKA_SHADER_REPLACE_DIR");
    let dir = package
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| repo().join("target/shader-replace"));
    assert!(
        dir.is_dir(),
        "missing {}: build larp first or set VODKA_SHADER_REPLACE_DIR to a staged shader-replace folder",
        dir.display()
    );
    let expected: BTreeSet<_> = V072_SHADER_FILES.lines().collect();
    assert_eq!(expected.len(), 183);
    let mut names = Vec::new();
    for path in files(&dir) {
        let name = path
            .strip_prefix(&dir)
            .unwrap()
            .to_str()
            .unwrap()
            .replace('\\', "/");
        let Some((stem, ext)) = name.rsplit_once('.') else {
            continue;
        };
        if !matches!(
            ext.to_ascii_lowercase().as_str(),
            "dxil" | "views" | "interface" | "cbvs" | "srvs" | "tsrvs" | "tuavs"
        ) {
            continue;
        }
        // apps/larp builds retired shaders too. Only the packager excludes them.
        if package.is_none() && RETIRED.contains(&stem) {
            continue;
        }
        assert!(
            expected.contains(name.as_str()),
            "unexpected replacement: {name}"
        );
        assert!(
            path.metadata().unwrap().len() > 0,
            "empty replacement: {name}"
        );
        names.push(name);
    }
    names.sort();
    for &name in &expected {
        assert!(
            names.binary_search_by(|s| s.as_str().cmp(name)).is_ok(),
            "missing replacement: {name}"
        );
    }
}

// The v0.7.2 package establishes the replacement filename set. The AMD
// experimental build intentionally uses newer compiled shader outputs.
const V072_SHADER_FILES: &str = "\
002e93a6cc2aa355.compute.dxil
002e93a6cc2aa355.compute.interface
002e93a6cc2aa355.compute.views
02737aba304c298a.compute.dxil
02737aba304c298a.compute.views
07c93bfb77fecebb.compute.dxil
07c93bfb77fecebb.compute.interface
07c93bfb77fecebb.compute.views
07fb4c723c4241ed.compute.dxil
0873f80dd84a3c5c.compute.dxil
0873f80dd84a3c5c.compute.views
08e50a381bf0a55d.compute.dxil
08e50a381bf0a55d.compute.views
0908c3a85098c08c.compute.dxil
0aa7934094794dbf.compute.dxil
0e64f14fae060d04.compute.dxil
0e64f14fae060d04.compute.interface
0e64f14fae060d04.compute.views
0f9382de73901605.compute.dxil
0f9382de73901605.compute.views
0fa0a1fcb90a8d21.compute.dxil
0fa0a1fcb90a8d21.compute.views
1250dc0656b3c091.compute.dxil
1250dc0656b3c091.compute.views
136986812880cead.compute.dxil
17829ac71aab4e8d.compute.dxil
17829ac71aab4e8d.compute.views
191ecaed66eea3b1.compute.dxil
1aa247ed3653b616.compute.dxil
1f1fbd86759b3da2.compute.dxil
221925bf9ed4e06e.compute.dxil
221925bf9ed4e06e.compute.views
22f3f0f74693bff9.compute.dxil
22f3f0f74693bff9.compute.views
2561af9577c47289.compute.dxil
2dc364df5d3278b8.compute.cbvs
2dc364df5d3278b8.compute.dxil
2dc364df5d3278b8.compute.srvs
2dc364df5d3278b8.compute.tsrvs
2dc364df5d3278b8.compute.tuavs
306e8053bb5c7b83.compute.dxil
306e8053bb5c7b83.compute.views
32ed072b9f845048.compute.dxil
32ed072b9f845048.compute.views
34fb51b8a0312e82.compute.cbvs
34fb51b8a0312e82.compute.dxil
34fb51b8a0312e82.compute.srvs
34fb51b8a0312e82.compute.tsrvs
34fb51b8a0312e82.compute.tuavs
3592426e3e9142d8.compute.dxil
3592426e3e9142d8.compute.views
36f04a4ed0ad1d9b.compute.dxil
36f04a4ed0ad1d9b.compute.views
381ef16494cc782d.compute.dxil
381ef16494cc782d.compute.views
3adb6fc86da11a5b.compute.dxil
3adb6fc86da11a5b.compute.views
3d121c93c7f9a057.compute.dxil
3d121c93c7f9a057.compute.views
41d9434155880e8a.compute.dxil
41d9434155880e8a.compute.views
43ce3255529b200a.compute.dxil
43ce3255529b200a.compute.views
47c46db387f30d7e.compute.dxil
47c46db387f30d7e.compute.views
4e816e1ef600ddcf.compute.dxil
4e816e1ef600ddcf.compute.views
51ada146938b49a2.compute.dxil
51ada146938b49a2.compute.views
534b3645dd344ab2.compute.dxil
534b3645dd344ab2.compute.views
559d9f0184e15fe3.compute.dxil
559d9f0184e15fe3.compute.views
5f13c9550dc4ab39.compute.dxil
5f13c9550dc4ab39.compute.views
645f920002a6a43f.compute.dxil
645f920002a6a43f.compute.views
6871d6e4b3ac9a10.compute.dxil
693d1d787d4a22eb.compute.dxil
693d1d787d4a22eb.compute.views
6d7fe7745ab9c6d8.compute.dxil
6d7fe7745ab9c6d8.compute.views
6f225b641c5b0708.compute.dxil
7c1419b5888b6d38.compute.dxil
7c649c422f6208e4.pixel.dxil
7ec122fc9eedf367.compute.dxil
7ec122fc9eedf367.compute.views
813783478ebb80e6.compute.dxil
813783478ebb80e6.compute.views
881646f629ed5b13.compute.dxil
881646f629ed5b13.compute.views
8e5d070d8d4793ea.compute.dxil
8e5d070d8d4793ea.compute.views
926c46bab3b86bd6.compute.dxil
940c2635dc1312f4.compute.cbvs
940c2635dc1312f4.compute.dxil
940c2635dc1312f4.compute.srvs
940c2635dc1312f4.compute.tsrvs
940c2635dc1312f4.compute.tuavs
96ccb14ef981fd85.compute.dxil
96ccb14ef981fd85.compute.interface
96ccb14ef981fd85.compute.views
9701445db7a7e2f9.compute.dxil
9701445db7a7e2f9.compute.views
9ac4b1d124bf5473.compute.dxil
9ac4b1d124bf5473.compute.views
9ad3577822ed8af2.compute.dxil
9ad3577822ed8af2.compute.views
a10179ab7eda0dc3.compute.dxil
a1b20bc47e3c9597.compute.dxil
a1b20bc47e3c9597.compute.views
a1bf269d5b19f025.compute.dxil
a25ed0e3d4d521ba.compute.dxil
a41f0b553a07e79d.compute.dxil
a41f0b553a07e79d.compute.views
a74a0746279f960d.compute.dxil
a74a0746279f960d.compute.views
a96bb7e19625fc8d.compute.dxil
a96bb7e19625fc8d.compute.views
aeb93e0888250bd3.compute.dxil
aeb93e0888250bd3.compute.views
afeea48bbb9913ad.compute.dxil
afeea48bbb9913ad.compute.views
b0f711280e298008.compute.dxil
b0f711280e298008.compute.views
b1317a69b11072be.compute.dxil
b1e1f8b58b12a8bb.compute.dxil
b1e1f8b58b12a8bb.compute.views
b1eb5db361c10621.compute.dxil
b58eb3ca6ee46427.compute.dxil
b58eb3ca6ee46427.compute.views
b8f3f7979d6bbc50.compute.dxil
b96880482a17f632.compute.dxil
be1e7049f0bd75d0.compute.dxil
be1e7049f0bd75d0.compute.views
be59cd593738e557.compute.dxil
be59cd593738e557.compute.views
c07823591d4c66c0.compute.dxil
c2d3fdeffa839418.compute.dxil
c2d3fdeffa839418.compute.views
c3f65a5eb6b8cbb3.pixel.dxil
c4183d3cbee28e8e.compute.dxil
c44697c4f620d86e.compute.dxil
c44697c4f620d86e.compute.views
ca91c1392fd098a4.compute.dxil
ca91c1392fd098a4.compute.views
caf96a3229145fa6.compute.dxil
caf96a3229145fa6.compute.views
d3c330847c597f3c.compute.dxil
d50c03da6d935d87.compute.dxil
d50c03da6d935d87.compute.views
d5f6125b52723fc9.compute.dxil
d5f6125b52723fc9.compute.views
d72397c79be4bd1a.compute.dxil
dbdbf36298727135.compute.dxil
dbdbf36298727135.compute.interface
dbdbf36298727135.compute.views
e4a9f58e3acfcf7b.compute.dxil
e4a9f58e3acfcf7b.compute.interface
e8c962358d862e3f.compute.dxil
e8c962358d862e3f.compute.views
e9c39e7efe3c508d.compute.dxil
e9c39e7efe3c508d.compute.views
eae3498e6553afa8.compute.dxil
ecbdc68c0c21db6f.compute.dxil
f0c91b4d2578f5bf.compute.cbvs
f0c91b4d2578f5bf.compute.dxil
f0c91b4d2578f5bf.compute.srvs
f0c91b4d2578f5bf.compute.tsrvs
f0c91b4d2578f5bf.compute.tuavs
f22a76fcb967ee59.compute.dxil
f22a76fcb967ee59.compute.views
f607780aa8e502d0.compute.dxil
f607780aa8e502d0.compute.views
f656e96a62bb116b.compute.dxil
f656e96a62bb116b.compute.views
f76abe011ea678b3.compute.dxil
f76abe011ea678b3.compute.views
fb515ca95d694c18.compute.dxil
fb515ca95d694c18.compute.views
ffd9788ba9fec033.compute.dxil
ffd9788ba9fec033.compute.views
nvidia-od/191ecaed66eea3b1.compute.dxil
";
