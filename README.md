# Gilded Roots

A modern, native family-history program for Windows, macOS and Linux, in the spirit of the classic
desktop genealogy programs. Your tree stays on your computer, in a visible folder, in an open format.

Written in Rust with [egui](https://github.com/emilk/egui). No account, no subscription, no cloud.

## Privacy first

Family history is personal. Gilded Roots is built so that it stays yours:

- **No account** and **no subscription**. Install it and start.
- **No advertising** and **no tracking**. The program contacts no server unless you ask it to check for a new
  version (Help menu), and then it only reads the version number on GitHub.
- **Nothing is uploaded.** Your tree, photos and documents stay in a folder on your own computer
  (`Documents/Gilded Roots`), which you can move, back up or copy as you like.
- **You decide what living people's details leave your computer.** Printouts and reports can hide living
  people, and GEDCOM can be exported with living people kept private.
- **Works offline**, including the map and the built-in user guide.

## Moving from another program

Coming from an older genealogy program? Choose **Import an existing family tree** and pick a GEDCOM (`.ged`)
file exported from it. Ancestral Quest `.aq` files (and `.aqz` backups) open directly too, with notes, sources,
events and photo links. PAF 5 `.paf` files can also be opened directly: names, births, deaths, marriages and
every family link are read without needing PAF itself. If a `.paf` file also has christenings, burials, LDS
ordinances, notes, sources or photos, export a GEDCOM from PAF instead (**File > Export**) and import that, so
those come across too. The import report shows exactly how many people, families, sources, citations, notes
and photos came across, and anything that could not be carried over. Your original file is never changed.

## Features

- **Safe by design.** Atomic saves with read-back verification, a kept previous version, daily
  checksummed backups for 14 days, automatic recovery from damaged files, and a visible
  `Documents/Gilded Roots` data folder that you can relocate.
- **GEDCOM in and out.** Opens PAF 5 `.paf` and Ancestral Quest `.aq` files directly. Reads GEDCOM 5.5 / 5.5.1 (UTF-8, UTF-16, ANSEL, Windows ANSI) and GEDCOM 7 / GEDZIP from PAF, Ancestry,
  FamilySearch, MyHeritage, RootsMagic, Gramps and others. Anything the app has no field for is preserved and
  written back. Exports GEDCOM 5.5.1, GEDCOM 7 and GEDZIP (with photos). Every import and export is checked and reported.
- **Real sources and citations.** Reusable source records, repositories, page/entry references, URLs, access
  dates, transcriptions and quality ratings, attached to people, events and families.
- **Safer merging.** Name and birth year are only clues. Merges happen on a side-by-side review screen that
  compares parents, spouses, children and conflicting facts, and needs your confirmation.
- **Complex families.** Several sets of parents, adoption, step, foster and guardian relationships kept
  separate from biological ones, multiple partnerships, derived step/half relatives, and associations such as
  godparent or guardian.
- **Photo books, wall charts and record forms.** A coffee-table photo book of one family, filled in from the
  tree, to print at home or at a print shop; wall charts on one huge sheet for a plotter, including a traditional
  pedigree of 15 generations and more; pedigree charts, family group records and portrait charts as PDFs.
- **Your files open inside the program.** Word, Pages, RTF, OpenDocument, spreadsheets, emails, saved web pages,
  PDFs and pictures open in a window of their own, with a preview of the first page; recordings play in a small
  built-in player and show the picture or words stored in them.
- **Memories and albums.** Every person's photos, documents, stories and recordings, together with the pictures on
  their sources and their research files; albums of any number of people, such as "Reunion 1985".
- **What to look for next.** For each person, the facts still missing, the censuses they should be in (US, UK,
  Canada, Ireland and Norway), draft cards, passenger lists and obituaries to try, each with a search on
  FamilySearch and a one-click to-do; and their **censuses side by side**, with ages and birthplaces that don't
  agree shown in orange.
- **Charts, reports and tools.** Pedigree (in several styles, up to 15 generations on screen), family and
  descendant views, fan chart, hourglass, bowtie, father's and mother's lines and lifespan charts, a sortable People table (saves as CSV), relationship finder, data checker, duplicate finder, printable
  charts and group sheets, bibliography, photos, documents and recorded stories.
- **Research tools.** Research to-do lists (exported as `_TODO`), a Places explorer that finds and fixes places
  spelled more than one way, face tagging in photos with face-crop portraits, a built-in PDF viewer, an offline Map of where your family lived, Memories (stories,
  recordings, documents and notes), bookmarks and recent people.
- **Fast to get around.** Quick jump (Ctrl/Cmd+K) to any person or command, F-key shortcuts, a History of changes
  you can step back through, and saved daily versions you can browse and restore one person from.
- **Comfortable to read.** Adjustable text size, name and date styles, dockable panels with saved layouts, full screen.
- **Share it.** A family website made from the tree (works from a USB stick, no internet, living people left out),
  GEDCOM 5.5.1, GEDCOM 7 and GEDZIP exports, and password-locked archives.
- **Archive and protect.** One-file Family Tree Archives with every photo and document (lockable with a password), backups on your
  schedule with a second copy on a USB stick or drive, saved daily versions, and a sample family to practise on.
- **Research tools.** Research journal, confidence ratings on every fact, historical events in timelines,
  family statistics, a smarter duplicate finder, a report designer, and separate trees for separate projects.
- **Research tab.** Your own research files kept with the tree: archived emails (.eml, .mbox from Gmail or Apple
  Mail, Outlook .msg) read right in the program with their attachments, scanned notes and letters, recordings,
  PDFs, documents and saved web pages. Tag and search them, link them to the people, facts and families they are
  about, type a transcription, and cite one as a source's evidence in one click. Also theories (evidence for and
  against), a letters log, a research notepad (F10), and **Search everything** across the whole tree.
- **DNA**, laid out the way the testing companies show it. Ethnicity under each company's headings with a bar and
  a map (pasted from the site, or FamilyTreeDNA's myOrigins file); match lists with shared cM and a "How related?"
  guide. Y-DNA markers imported all at once (up to 838 from a Big Y) in FamilyTreeDNA's panels; an mtDNA
  full-sequence (FASTA) file compared with the reference and shown as HVR1, HVR2 and coding-region tables; and the
  direct father's or mother's line drawn on the map. Match lists import from CSV, tab-separated and Excel files
  exported by FTDNA, 23andMe, MyHeritage and others. Raw DNA data is never needed.
- **Printable forms.** Blank family group sheets and 4- or 5-generation pedigree charts (plain or with LDS
  ordinance boxes), and census worksheets for the US (1790–1950), Canada (1851–1931) and England and Wales
  (1841–1921).
- **Tombstone calculator.** Turns a gravestone's death date and age ("aged 72 years, 3 months, 10 days") into a
  birth date or range and saves it with a gravestone source.
- **Map** in a clean flat style that can match the app's colours, and wraps around the world.
- **Portable versions** for Windows, Mac and Linux that run from a USB drive with the data beside them.

## Planned

- A certificate of your DNA results, and a Scottish clan chart
- Updating from inside the app: download the new version, verify it and restart
- Optional online features, such as working with FamilySearch, that stay off until you turn them on yourself

## Install

Download the file for your system from the [Releases](../../releases) page. There is one download per system,
plus a [README](../../releases/latest/download/README.pdf) explaining how to open it:

| System | File | Portable copy (USB drive) |
| --- | --- | --- |
| Windows 10 / 11 | `GildedRoots-Windows-Setup.exe` | The installer asks: **Install on this computer** or **Portable** (pick your USB drive) |
| macOS 11+ (Apple chip and Intel, one app) | `GildedRoots-Mac.dmg` | Drag the **Portable (USB drive)** folder from the dmg onto your drive |
| Linux 64-bit | `GildedRoots-Linux.tar.gz` | Unpack, then run `./install.sh`, or copy the **Portable (USB drive)** folder onto your drive |

A portable copy keeps everything (trees, photos, backups, settings) in a `FamilyTreeData` folder next to the
program, and nothing is written to the computer it is plugged into. Keep the two side by side. On a Mac, if the
program says portable mode cannot be used, run `xattr -dr com.apple.quarantine` on the app once (details in the
README). An installed copy can also be made portable with **Tools > Make portable**.

## Build from source

```
cargo run --release
```

Install [Rust](https://rustup.rs) 1.92 or newer (if you already have Rust, run `rustup update`). On Linux you also need GTK and graphics headers:

```
sudo apt install build-essential pkg-config libgtk-3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libasound2-dev
```

On macOS run `xcode-select --install` first, and `bash build-mac.sh` to make a double-clickable app.
Full platform notes are in [`README.txt`](README.txt).

## Where your data lives

`Documents/Gilded Roots/tree.json`, plus `media/` and `backups/`. Move it with **Tools → Move my data
folder…**. If that folder is inside iCloud, OneDrive or Dropbox, the app warns you, because live syncing can
conflict with saves.

## Documentation

- [User guide](docs/USER_GUIDE.md): getting started, then every menu and tool, step by step (also built in: press F1)
- In the program, **Help > Guided tour** walks you through the basics on a practice family
- [Changelog](CHANGELOG.md): what has been built
- [Contributing](CONTRIBUTING.md): building, testing and project layout

## Support

Donations are entirely optional, go to the author personally, and are not tax-deductible.

Gilded Roots is free. If you enjoy it and would like to help with its development, a small donation, even $5,
is very much appreciated. It is entirely optional, and donations are voluntary gifts that do not buy features
or support. Thank you!

[Donate with PayPal](https://www.paypal.me/doylemcintosh).

## Questions and bug reports

Please use the **Issues** tab of this repository. Include your operating system, the Gilded Roots version
(Help > About) and what you were doing. Never attach your real tree file to a public issue: it contains
names and dates of living people. A small made-up example, or a screenshot, is enough.

## Trademarks

Gilded Roots is an independent project. It is not affiliated with, endorsed by or connected to FamilySearch,
The Church of Jesus Christ of Latter-day Saints, Ancestry, MyHeritage, RootsMagic or any other company named in
this project. Personal Ancestral File (PAF) and the other product names are trademarks of their owners and are
used only to describe compatibility (for example, "imports GEDCOM files exported from PAF").

## Author

Created and maintained by **Doyle McIntosh (DGMCINT)**

## License

MIT. See [LICENSE](LICENSE). Gilded Roots is built with open-source libraries under permissive licences (MIT,
Apache-2.0, BSD, Zlib and similar); map data comes from Natural Earth (public domain) and GeoNames (CC BY 4.0). Their notices are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) and in the
program under **Help > Open-source licences**.
