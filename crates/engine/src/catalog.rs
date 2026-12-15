//! The parity catalog: the incumbent workstation's main-menu actions, written down from observing
//! its menus and regrouped under Audiometric DW's own menus (File, Edit, Create, View, Options,
//! Help), each entry paired with the command id that implements (or will implement) it. An entry
//! is *live* when that command is registered, so the catalog is both the parity metric
//! (`cargo xtask parity`) and the work list. Vendor-only items (store, account, cloud
//! subscription) are left out: they have no open-source equivalent.

use crate::{COMMANDS, LINKS};

/// (menu path, command id)
pub const CATALOG: &[(&str, &str)] = &[
    ("File/New", "file.new"),
    ("File/New from template", "file.newFromTemplate"),
    ("File/Open", "file.open"),
    ("File/Save", "file.save"),
    ("File/Save as", "file.saveAs"),
    ("File/Save new version", "file.saveNewVersion"),
    ("File/Save as template", "file.saveAsTemplate"),
    ("File/Export/Pack project with samples (zip)", "file.exportZip"),
    ("File/Import/MIDI file", "file.importMidi"),
    ("File/Import/Audio file", "file.importSample"),
    ("File/Export/WAV file", "file.export"),
    ("File/Export/MP3 file", "file.exportMp3"),
    ("File/Export/OGG file", "file.exportOgg"),
    ("File/Export/FLAC file", "file.exportFlac"),
    ("File/Export/MIDI file", "file.exportMidi"),
    ("File/Export/Project data files", "file.exportData"),
    ("File/Export/All playlist tracks (stems)", "file.exportStems"),
    ("File/Revert to last backup", "file.revert"),
    ("File/Exit", "file.exit"),
    ("Edit/Undo", "edit.undo"),
    ("Edit/Redo", "edit.redo"),
    ("Edit/Undo history", "view.undoHistory"),
    ("Edit/Cut", "edit.cut"),
    ("Edit/Copy", "edit.copy"),
    ("Edit/Paste", "edit.paste"),
    ("Edit/Patterns/Transpose", "pattern.transpose"),
    ("Edit/Patterns/Render as audio clip", "pattern.render"),
    ("Edit/Patterns/Quick render as audio clip", "pattern.quickRender"),
    ("Edit/Patterns/Render and replace", "pattern.renderAndReplace"),
    ("Edit/Macros/Select unused channels", "channel.selectUnused"),
    ("Edit/Macros/Purge unused audio clips", "tools.purgeAudioClips"),
    ("Edit/Macros/Lock all playlist tracks to content", "playlist.lockTracks"),
    ("Edit/Macros/Unlock all playlist tracks from content", "playlist.unlockTracks"),
    ("Edit/Macros/Reset empty playlist tracks", "playlist.resetEmptyTracks"),
    ("Create/Instrument channel", "channel.add"),
    ("Create/Effect", "mixer.addEffect"),
    ("Create/Plugin picker", "view.pluginPicker"),
    ("Create/Browse presets", "view.presets"),
    ("Create/Automation for last tweaked parameter", "automation.addForLastTweaked"),
    ("Create/Pattern", "pattern.add"),
    ("Create/Patterns/Find first empty", "pattern.firstEmpty"),
    ("Create/Patterns/Find next empty", "pattern.add"),
    ("Create/Patterns/Insert one", "pattern.insert"),
    ("Create/Patterns/Clone", "pattern.clone"),
    ("Create/Patterns/Delete", "pattern.remove"),
    ("Create/Patterns/Move up", "pattern.moveUp"),
    ("Create/Patterns/Move down", "pattern.moveDown"),
    ("Create/Patterns/Split by channel", "pattern.splitByChannel"),
    ("Create/Patterns/Rename and color", "pattern.set"),
    ("Create/Patterns/Random color", "pattern.randomColor"),
    ("Create/Patterns/Set time signature", "pattern.timeSignature"),
    ("Create/Patterns/Select in playlist", "pattern.selectInPlaylist"),
    ("Create/Patterns/Open in project browser", "pattern.showInBrowser"),
    ("Create/Riff machine", "tools.riffMachine"),
    ("Create/Chord progression tool", "tools.chordProgression"),
    ("Create/Stem separation", "tools.stems"),
    ("Create/One-click audio recording", "tools.recordAudio"),
    ("Create/Control creator", "tools.controlCreator"),
    ("Create/Dump score log to selected pattern", "tools.dumpScoreLog"),
    ("Create/Clear log", "tools.clearScoreLog"),
    ("View/Timeline", "view.playlist"),
    ("View/Channel rack", "view.channelRack"),
    ("View/Piano roll", "view.pianoRoll"),
    ("View/Mixer", "view.mixer"),
    ("View/Browser", "view.browser"),
    ("View/Touch controller", "view.touchController"),
    ("View/Tempo tapper", "view.tempoTapper"),
    ("View/Script output", "view.scriptOutput"),
    ("View/Toolbars", "view.toolbars"),
    ("View/Plugin performance monitor", "view.performanceMonitor"),
    ("View/Generators in use", "view.generatorsInUse"),
    ("View/Effects in use", "view.effectsInUse"),
    ("View/Project picker", "view.projectPicker"),
    ("View/Plugin picker", "view.pluginPicker"),
    ("View/Background", "view.background"),
    ("View/Arrange windows", "view.arrange"),
    ("View/Close all windows", "view.closeAll"),
    ("View/Close all plugin windows", "view.closePlugins"),
    ("View/Close all unfocused windows", "view.closeUnfocused"),
    ("View/Align all channel editors", "view.alignEditors"),
    ("View/Remote control", "view.remoteControl"),
    ("View/Plugin database", "view.pluginDatabase"),
    ("View/Browser find", "tools.browserFind"),
    ("View/Last tweaked", "tools.lastTweaked"),
    ("Options/MIDI settings", "options.midi"),
    ("Options/Audio settings", "options.audio"),
    ("Options/General settings", "options.general"),
    ("Options/File settings", "options.files"),
    ("Options/Theme settings", "options.theme"),
    ("Options/Manage plugins", "options.plugins"),
    ("Options/Project general settings", "options.project"),
    ("Options/Project info", "options.projectInfo"),
    ("Options/Debugging log", "options.log"),
    ("Options/Enable MIDI remote control", "options.midiRemote"),
    ("Options/Enable MIDI output", "options.midiOutput"),
    ("Options/Enable MIDI master sync", "options.midiSync"),
    ("Options/Typing keyboard to piano", "options.typingKeyboard"),
    ("Options/Metronome", "options.metronome"),
    ("Options/Recording precount", "options.precount"),
    ("Options/Start on input", "options.startOnInput"),
    ("Options/Blend recorded notes", "options.blendNotes"),
    ("Options/Step edit", "options.stepEdit"),
    ("Options/Loop record", "options.loopRecord"),
    ("Options/Auto scrolling", "options.autoScroll"),
    ("Options/Enable groups", "options.groups"),
    ("Options/Multilink to controllers", "options.multilink"),
    ("Options/Stop sound", "transport.panic"),
    ("Options/Cancel recording", "transport.cancelRecording"),
    ("Options/Prepare for performance mode", "tools.performanceMode"),
    ("Options/Prepare for MIDI export", "tools.prepareMidiExport"),
    ("Options/Switch smart disable for all plugins", "tools.smartDisable"),
    ("Help/Help index", "help.index"),
    ("Help/Tutorials", "help.tutorials"),
    ("Help/Diagnostics", "help.diagnostics"),
    ("Help/What's new", "help.whatsNew"),
    ("Help/Homepage", "help.website"),
    ("Help/Community", "help.discord"),
    ("Help/About", "help.about"),
];

/// RFC-0052 hand marks for catalog ids that aren't engine commands: `(id, headless, reach, why)`.
///
/// `headless` is `no` or `partial`; `reach` is `window` (needs a desktop window, dialog or pointer),
/// `os` (needs an OS service the engine doesn't wrap) or `engine-gap` (could be an engine command,
/// isn't one yet). `yes` is never written here: an id is `yes` only when it is in [`COMMANDS`], the
/// registry `loopcraft-cli` and the MCP server load. A [`LINKS`] entry is live for the menu but opens
/// a web page, so it is not `yes`. An unmarked id is `unknown`; [`headless_errors`] rejects stale marks.
pub const HEADLESS: &[(&str, &str, &str, &str)] = &[
    ("tools.stems", "no", "engine-gap", "stem separation could be an engine command"),
    ("help.index", "no", "os", "opens a web page in the browser"),
    ("help.tutorials", "no", "os", "opens a web page in the browser"),
    ("help.whatsNew", "no", "os", "opens a web page in the browser"),
    ("help.website", "no", "os", "opens a web page in the browser"),
    ("help.discord", "no", "os", "opens a web page in the browser"),
];

/// Whether `id` is an engine command (not a link).
pub fn is_command(id: &str) -> bool {
    COMMANDS.iter().any(|c| c.id == id)
}

/// The RFC-0052 `(headless, reach, why)` of a catalog id: `yes` for an engine command, else its
/// mark in `marks`, else `unknown`.
pub fn headless_of<'a>(id: &str, command: bool, marks: &[(&'a str, &'a str, &'a str, &'a str)]) -> (&'a str, Option<&'a str>, &'a str) {
    if command {
        return ("yes", None, "");
    }
    marks.iter().find(|m| m.0 == id).map_or(("unknown", None, ""), |m| (m.1, Some(m.2), m.3))
}

/// Problems with `marks` against `ids` (`(id, is engine command)`): bad values, repeats, ids not
/// in the catalog, and marks on engine commands (they would hide a `yes`).
pub fn headless_errors(marks: &[(&str, &str, &str, &str)], ids: &[(&str, bool)]) -> Vec<String> {
    let mut errs = Vec::new();
    for (i, (id, value, reach, _)) in marks.iter().enumerate() {
        if !matches!(*value, "no" | "partial") {
            errs.push(format!("headless mark `{id}`: `{value}` is not `no` or `partial` (`yes` comes from the registry)"));
        }
        if !matches!(*reach, "window" | "os" | "engine-gap") {
            errs.push(format!("headless mark `{id}`: reach `{reach}` is not window, os or engine-gap"));
        }
        if marks[..i].iter().any(|m| m.0 == *id) {
            errs.push(format!("headless mark `{id}` is written twice"));
        }
        match ids.iter().find(|x| x.0 == *id) {
            None => errs.push(format!("headless mark `{id}` is not a catalog id")),
            Some((_, true)) => errs.push(format!("headless mark `{id}` is stale: it is an engine command, so it is `yes`")),
            Some(_) => {}
        }
    }
    errs
}

pub fn is_live(command: &str) -> bool {
    COMMANDS.iter().any(|c| c.id == command) || LINKS.iter().any(|l| l.0 == command)
}

/// (live entries, total entries)
pub fn parity() -> (usize, usize) {
    (CATALOG.iter().filter(|(_, id)| is_live(id)).count(), CATALOG.len())
}

/// The parity report as Markdown (`docs/parity.md`).
pub fn report() -> String {
    let (live, total) = parity();
    let mut out = format!(
        "# Menu parity\n\nGenerated by `cargo xtask parity`; do not edit.\n\n**{live} of {total} catalogued menu actions are live ({:.0}%).** This measures breadth of the menu tree only: \
         see [ROADMAP.md](../ROADMAP.md) for instruments, effects, editors and file formats.\n\n",
        100.0 * live as f64 / total.max(1) as f64
    );
    let mut rows = String::new();
    let mut values: Vec<(&str, Option<&str>)> = Vec::new();
    for (path, id) in CATALOG {
        let (value, reach, why) = headless_of(id, is_command(id), HEADLESS);
        values.push((value, reach));
        let cell = reach.map_or_else(|| value.to_string(), |r| format!("{value}, reach: {r} ({why})"));
        rows += &format!("| {} | {} | `{id}` | {cell} |\n", if is_live(id) { "âœ…" } else { "Â·" }, path.replace('/', " â–¸ "));
    }
    let count = |v: &str| values.iter().filter(|h| h.0 == v).count();
    let no = |r: &str| values.iter().filter(|h| h.0 == "no" && h.1 == Some(r)).count();
    out += &format!(
        "**Headless ([RFC-0052](https://github.com/storytold/craft-contrib/blob/main/rfcs/0052-headless-reach.md)): {} yes, {} no (window {}, os {}, engine-gap {}), {} partial, {} unknown.** \
         An action is `headless: yes` when its id is an engine command, so `loopcraft-cli` and the MCP server reach it; a help link \
         is live in the menu but opens the browser. Other values are the hand marks in `HEADLESS` (`crates/engine/src/catalog.rs`).\n\n",
        count("yes"),
        count("no"),
        no("window"),
        no("os"),
        no("engine-gap"),
        count("partial"),
        count("unknown")
    );
    out += "| | Menu action | Command | Headless |\n|:-:|---|---|---|\n";
    out + &rows
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The floor only ever rises: raise it whenever commands land.
    const FLOOR: usize = 115;

    #[test]
    fn parity_never_drops() {
        let (live, total) = parity();
        assert!(live >= FLOOR, "menu parity fell to {live}/{total}; a catalogued command was removed or renamed");
        assert!(report().contains("| âœ… | File â–¸ New | `file.new` | yes |"));
    }

    #[test]
    fn headless_marks_are_current() {
        let ids: Vec<(&str, bool)> = CATALOG.iter().map(|(_, id)| (*id, is_command(id))).collect();
        let errs = headless_errors(HEADLESS, &ids);
        assert!(errs.is_empty(), "{errs:?}");
    }

    #[test]
    fn a_link_is_live_but_not_headless() {
        let r = report();
        assert!(is_live("help.website") && !is_command("help.website"));
        assert!(r.contains("| `help.website` | no, reach: os"), "{r}");
        let yes = CATALOG.iter().filter(|(_, id)| is_command(id)).count();
        assert!(r.contains(&format!("{yes} yes,")), "{r}");
        assert!(yes < parity().0, "links count as live, not as headless");
    }

    #[test]
    fn bad_headless_marks_are_refused() {
        let ids = [("a.b", true), ("c.d", false)];
        let marks = [("c.d", "yes", "os", ""), ("c.d", "no", "desk", ""), ("a.b", "no", "os", ""), ("z.z", "no", "os", "")];
        let errs = headless_errors(&marks, &ids);
        for want in ["is not `no` or `partial`", "reach `desk`", "written twice", "`a.b` is stale", "`z.z` is not a catalog id"] {
            assert!(errs.iter().any(|e| e.contains(want)), "{want}: {errs:?}");
        }
        assert_eq!(headless_of("a.b", true, &marks).0, "yes");
        assert_eq!(headless_of("q.q", false, &marks).0, "unknown");
    }
}
