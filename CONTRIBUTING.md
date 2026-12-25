# Contributing

## Build and test

```
cargo build --release
cargo test --release
```

To test against your own GEDCOM files (they are never uploaded or stored):

```
FT_GED_SAMPLES=/path/to/folder cargo test --release real_world -- --nocapture
```

Each file should report `LOST 0`.

## How the program fits together

- **One window, redrawn every frame.** Gilded Roots uses [egui](https://github.com/emilk/egui), which draws
  the whole window many times a second from the program's state (no saved widgets). `update.rs` is the frame
  loop: it draws the menus, the tab that is showing and every open window, one function call each.
- **The tree is `Db`** (`model.rs`): people, families, sources, notes, media, research files and so on, saved
  as one JSON file. Nothing outside `Db` is part of the tree.
- **The program's state is `App`** (`app.rs`). Newer screens keep their state in `App.x` (the `Extra` struct),
  so the long `App` constructor stays readable. A window is open when its field in `App.x` is `Some` or `true`.
- **Clicks become `Action`s.** Menus, buttons and keys put an `Action` (an enum in `app.rs`) in `act`, and
  `actions.rs` carries it out after the frame is drawn, so drawing code never changes the tree while it reads it.
- **Undo** takes a copy of the tree when it changes: set `self.dirty = true` after changing `self.db`
  (and `self.x.next_label` to name the step in Edit > Undo).
- **Text on screen** is written in English in the code, inside `tr("...")`, `trf("... {} ...", parts, values)`
  or `trv(...)` for text kept in a list. See Translations below.
- **Tests** live at the bottom of each file (`#[cfg(test)] mod tests`) and in `tests.rs`; `sweep.rs` opens every
  command and page on the sample family, and `fuzzread.rs` feeds damaged files to every reader.
- **Run `cargo clippy --release --all-targets`** before committing: it should give no warnings.

## Where things are

Every source file starts with a `//!` comment saying what it holds. In short:

**Start-up, state and the frame loop**

| File | What it holds |
| --- | --- |
| `main.rs` | Start-up, the list of files, start-up problem logging |
| `app.rs` | `App`, `Extra`, the `Action` enum, dialogs, undo and redo |
| `update.rs` | The frame loop that draws everything |
| `actions.rs` | What each `Action` does |
| `frame_checks.rs`, `frame_dialogs.rs`, `frame_files.rs`, `frame_keys.rs`, `frame_menus.rs`, `frame_people.rs`, `frame_sources.rs` | Parts of the frame loop: the data checker and merging, add-person dialogs, file windows, keyboard shortcuts, the menu bar, people windows, the sources window |
| `jump.rs` | Keyboard shortcuts and Quick jump |
| `toolbar.rs`, `toolbox.rs` | The toolbars, and the Research, Reports and Tools menus |
| `macmenu.rs` | The Mac's own menu bar |
| `look.rs` | The computer's own font and feel, and the Settings window |
| `settings.rs` | Saved settings, colour schemes, light and dark |
| `wallpaper.rs` | Pictures behind the window |
| `i18n.rs` | Languages (see Translations) |

**The tree and its files**

| File | What it holds |
| --- | --- |
| `model.rs` | The data: `Db`, `Person`, `Family`, events, sources, media, confidence levels, other name forms |
| `genealogy.rs` | Names, dates, relationships, merging people, places, the data checker |
| `storage.rs` | Folders, saving and loading, atomic writes, backups |
| `files.rs` | Import, export, archives, switching trees, adding people |
| `gedcom.rs` | GEDCOM 5.5.1 reading and writing; anything without a field is kept as raw lines and written back |
| `gedmerge.rs`, `gedcheck.rs` | Bringing one tree into another; checking nothing was lost on export |
| `ged7.rs` | GEDCOM 7 and GEDZIP |
| `paf.rs`, `aq.rs` | Reading PAF 5 (.paf) and Ancestral Quest (.aq/.aqz) files directly |
| `importopts.rs` | The Import options window |
| `review.rs` | Side-by-side merge review |
| `repair.rs` | Finding and taking out broken links |
| `archive.rs` | Family Tree Archives (one .zip with everything) |
| `familyrecord.rs` | The plain-text family record and the AI chat summary |
| `sexfill.rs` | Fill in missing sex: the clues, the lists of first names and the window |
| `couplewin.rs` | The Marriage, Parents, and Notes and sources windows |
| `mediafind.rs` | Finding photos and files a tree names but does not have, and copying them beside a family record |
| `winframe.rs` | The windows inside the program: their minimize, expand and close buttons |
| `winsize.rs` | The window's own size, and going back to it after filling the screen |
| `recordrest.rs` | The "Other details" of a family record: everything the readable part does not hold, found by reading the record back and comparing |
| `recordread.rs` | Rebuilding a tree from a plain-text family record, in any of the program's languages |
| `sample.rs`, `bigtree.rs` | The sample Harwood family; made-up trees of any size for speed tests |
| `placedata.rs`, `temples.rs` | Place-name and LDS temple data |

**Screens**

| File | What it holds |
| --- | --- |
| `views.rs` | Pedigree, descendants and family views, the person right-click menu, hover summaries |
| `pedstyles.rs` | The other pedigree styles |
| `homepage.rs` | The Home tab |
| `person.rs`, `person_header.rs`, `person_read.rs`, `person_edit.rs`, `person_relationships.rs`, `person_lds.rs`, `personmore.rs` | The Person page: its header, reading, editing, relationships and LDS ordinances |
| `lifeevents.rs`, `lines.rs` | A life as one list of events; father's and mother's lines |
| `table.rs` | The People tab (columns, editing cells, CSV) |
| `charts.rs`, `bowtie.rs` | The Charts tab (fan, hourglass, lifespans) and the bowtie chart |
| `fanclub.rs` | The friends and neighbors chart: who shares a record, event or photo, and drawing them |
| `mapview.rs` | The Map tab |
| `media.rs`, `mediainfo.rs`, `mediafolders.rs` | Photos, recordings and documents; the describe-files window; sorting the media folder |
| `memories.rs`, `albums.rs`, `slideshow.rs` | Memories, albums and the slideshow |
| `docview.rs`, `docread.rs`, `pdfview.rs`, `filewords.rs`, `filedrop.rs` | Showing documents, PDFs and pictures inside the program; the words in them for searching; dropped files |
| `audioplay.rs`, `soundlook.rs` | The recording player; what a recording holds besides sound |
| `dna.rs`, `dnaview.rs`, `dnaline.rs`, `mtseq.rs`, `haplos.rs` | The DNA tab: ethnicity and matches, its screens, Y-DNA and mtDNA, mtDNA sequences, haplogroup trees |
| `research.rs`, `theories.rs`, `journal.rs`, `notepad.rs`, `notepaper.rs`, `sticky.rs`, `clues.rs` | The Research tab, theories and letters, the research journal, the notepad and its paper, sticky notes and their board, what to look for next |
| `censuses.rs` | A person's censuses side by side |
| `notes.rs`, `richnote.rs`, `letters.rs`, `templates.rs` | Find and replace (and names in capitals), formatted notes, special letters, source templates |
| `searchall.rs`, `advsearch.rs`, `groups.rs` | Search everything, advanced search, groups |
| `windows.rs` | Smaller pop-up windows |
| `tools.rs`, `tombstone.rs`, `stats.rs` | Date calculator and Soundex, the tombstone calculator, family statistics |
| `help.rs`, `tour.rs` | The built-in user guide (`docs/USER_GUIDE.md`) and the guided tour |
| `newver.rs`, `feedback.rs` | Help > Check for a new version, Help > Send feedback (both only when the user asks) |

**Printing and charts on paper**

| File | What it holds |
| --- | --- |
| `reports.rs` | Printable reports as web pages: lists, summaries, calendars, scrapbook pages, report type |
| `reportwindow.rs` | The window reports open in |
| `books.rs`, `lists.rs`, `designer.rs` | Family history books, ready-made lists, the report designer |
| `census.rs`, `forms.rs` | Blank census forms and other blank forms |
| `pdfout.rs` | Writing PDFs directly, at any size |
| `wallchart.rs`, `wallwindow.rs`, `wallfan.rs`, `wallform.rs`, `wallmore.rs` | Wall charts: layout and PDF, the window, the fan, the numbered pedigree form, wheel and timeline |
| `recordforms.rs`, `dnacert.rs`, `clanposter.rs` | Pedigree and family group record PDFs, the DNA certificate, the clan heritage poster |
| `photobook.rs`, `bookwindow.rs` | The photo book maker (its page is built in `tools/photobook`) and its window |
| `website.rs` | The family website |

**Tests**

| File | What it holds |
| --- | --- |
| `tests.rs` | Tests across several files |
| `sweep.rs` | Every command and page on the sample family |
| `fuzzread.rs` | Damaged files fed to every reader (`FUZZ_N=3000` for a long run) |

**Other folders**

| Path | What it holds |
| --- | --- |
| `lang/` | One JSON file per language: English text to its translation (see `lang/README.md`) |
| `tools/` | Python helpers: translations, licences, wallpapers, map data, the README PDF, the photo book page |
| `assets/` | Fonts, map outlines, wallpapers, the sample family's pictures, the photo book page |
| `docs/` | The user guide and its pictures |
| `packaging/` | The Windows installer script and the Linux `.desktop` file |
| `.github/workflows/installers.yml` | The cloud build of the Mac, Windows and Linux downloads |

## Translations

1. Write the English in the code inside `tr`, `trf` or `trv`.
2. Run `python3 tools/lang_extract.py` to update `lang/en.json`.
3. For each language, put the new translations in a JSON file (English to translation) and run
   `python3 tools/lang_merge.py <code> <file>`; it checks that every `{}` is still there.

Names, places, dates and the user's own text are never translated.

## Guidelines

- Never lose user data: keep saves atomic and add a test for any new stored field's GEDCOM round trip.
- Bump `Db.ver` and add a `migrate` step when changing the saved format.
- Never decide automatically that two people are the same; always go through a review screen.
- Do not use the old program's name in the product name, and never copy its code, wording or icons
  (clean-room: work from what it does, as described in its user's guide).
- Everything works offline, with no accounts. Anything that uses the internet happens only when the user asks
  (Check for a new version, Send feedback, searching a website) and opens their own web browser.
- Keep living people private wherever the tree leaves the computer (exports, websites, reports, feedback).

## Maintainer

Gilded Roots is created and maintained by Doyle McIntosh (DGMCINT). Contributions are welcome through pull requests.

## Third-party notices

When dependencies change, regenerate `THIRD_PARTY_LICENSES.txt` with `python3 tools/make_licenses.py` (it is built into the program and shown under
Help > Open-source licences). Only permissive licences (MIT, Apache-2.0, BSD, Zlib, ISC and similar) should be added;
check a new dependency's licence before using it.
