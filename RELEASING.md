# Releasing Gilded Roots

How to put a new version on GitHub with installers for Windows, Mac and Linux. The installers are built by
GitHub (the **Build installers** workflow in `.github/workflows/installers.yml`), not on your own computer.

## 1. Before uploading

- [ ] `Cargo.toml` has the right `version` (1.0.0 for the first release). Help > About shows this number.
- [ ] `CHANGELOG.md` has a section for this version.
- [ ] In Finder, delete the stray file `.gitignore copy` from `ft-rust` (the real `.gitignore` already has
      everything in it).
- [ ] Never upload the `target` folder (it is huge and is rebuilt by GitHub). `.gitignore` keeps it out when
      using git.

Hidden files: `.github` and `.gitignore` start with a dot, so Finder hides them. Press **Cmd + Shift + .**
in Finder to show them. They must be uploaded: `.github` is what builds the installers.

## 2. Upload the code to GitHub

**On the website:** open the repository, choose **Add file > Upload files**, and drag in everything inside
`ft-rust` except `target` (including `.github`, `.gitignore`, `packaging`, `assets`, `icons`, `docs`,
`src`, `tools`, `tests_data` and the files at the top level). Write a message such as "Version 1.0.0" and
choose **Commit changes** to `main`.

**Or with git** (Terminal, in the `ft-rust` folder):

```
git add -A
git commit -m "Version 1.0.0"
git push
```

Files that must be on GitHub for the installers to build: `Cargo.toml`, `Cargo.lock`, `build.rs`, `src/`,
`assets/`, `icons/`, `packaging/gilded-roots.iss`, `packaging/gilded-roots.desktop`,
`packaging/PORTABLE-README.txt`, `LICENSE`, `README.txt`, `THIRD_PARTY_LICENSES.txt` and
`.github/workflows/installers.yml`.

## 3. Test build (recommended)

1. On GitHub open **Actions > Build installers > Run workflow**, keep `main`, and choose **Run workflow**.
2. Wait for all four jobs (Windows, Mac Apple Silicon, Mac Intel, Linux) to turn green. About 15 to 30 minutes.
3. Open the finished run and download the artifacts at the bottom. Try at least the Mac `.dmg` on your Mac:
   open it, import a GEDCOM and a `.paf`, print a blank form, open the DNA tab.
4. If a job is red, open it, copy the red error lines, and bring them to Claude.

A test build does not publish anything.

## 4. Publish the release

1. On GitHub open **Releases > Draft a new release**.
2. **Choose a tag:** type `v1.0.0` and choose **Create new tag: v1.0.0 on publish**. Target: `main`.
3. **Release title:** `Gilded Roots 1.0.0`.
4. **Description:** paste the release notes below.
5. Choose **Publish release**.

Publishing creates the tag, the tag starts the **Build installers** workflow, and when it finishes it attaches
the installers to the release by itself. After about 20 to 30 minutes the release should list these 4 files:

| File | For |
| --- | --- |
| `GildedRoots-Windows-Setup.exe` | Windows: installs on the computer, or sets up a portable copy |
| `GildedRoots-Mac.dmg` | Every Mac (Apple chip and Intel), with a portable folder inside |
| `GildedRoots-Linux.tar.gz` | Linux: `install.sh` for this user, with a portable folder inside |
| `README.pdf` | What to download and how to open it |

If no run appears under **Actions** a few minutes after publishing: **Actions > Build installers > Run
workflow**, set **Use workflow from** to **Tags > v1.0.0**, and run it. Started from a tag, it still attaches
the files to the release.

## 5. After publishing

- [ ] Download one installer from the release page itself and open it, to check the public link works.
- [ ] Repository **About** (gear icon on the main page): a short description, for example "Free, offline family
      history program for Windows, Mac and Linux.", and topics such as
      `genealogy`, `family-tree`, `gedcom`, `paf`, `rust`.
- [ ] **Settings > General > Features:** Issues ticked (the README sends bug reports there). The Sponsor
      button comes from `.github/FUNDING.yml`.

## Later versions

1. Change `version` in `Cargo.toml` (for example 1.0.1 for fixes, 1.1.0 for new features).
2. Add a section at the top of `CHANGELOG.md`.
3. Upload as in step 2, then publish a release with the matching tag (`v1.0.1`).

The Windows installer keeps the same AppId in every version, so a new version installs over the old one.
Nobody's family tree is touched: it lives in `Documents/Gilded Roots`, which installing or uninstalling never
removes.

## Release notes for 1.5.2 (paste into the release description)

```
Gilded Roots 1.5.2: a privacy fix, please update

Free, offline family history for Windows, Mac and Linux. No account, no subscription, nothing uploaded.

What's fixed
- "Keep living people private", the family website and private copies now leave out everyone who may be
  living: those marked Living, and anyone born in the last 110 years with no death entered.
  Earlier versions left out only people marked Living, so living relatives could be shown, most of all in
  trees brought in from other programs, which rarely mark who is living.
- The Print window, record forms and wall charts say so when the person a chart is about counts as living.
  Untick the box to print your own chart in full.

If you have shared a family website or a private GEDCOM file made with an earlier version, please make it
again with 1.5.2 and replace the old one.
```

## Release notes for 1.5.1 (paste into the release description)

```
Gilded Roots 1.5.1

Free, offline family history for Windows, Mac and Linux. No account, no subscription, nothing uploaded.

What's new
- The windows inside Gilded Roots now have ordinary buttons at the top right: minimize, expand and close.
  An expanded window fills the program, and the same button puts it back. A minimized window waits as a
  small bar at the bottom left; click it to bring it back.
- View > Fill the screen, Full screen and Back to the size it was before now work in any order, and the
  window goes back to the size and place it had.
- Each chart keeps its own zoom: zooming the descendants no longer zooms the pedigree too.
```

## Release notes for 1.5.0 (paste into the release description)

```
Gilded Roots 1.5.0

Free, offline family history for Windows, Mac and Linux. No account, no subscription, nothing uploaded.

What's new

DNA
- DNA certificate (Reports > Forms, or Certificate... on the DNA tab): a framed certificate of a
  Y-DNA, mtDNA or ethnicity result. It names your haplogroup with a plain title, tells that branch's
  story, maps its route out of Africa, lists your markers and shows your direct line. A second page
  draws the branch tree down to your branch. Five styles, Letter or A4, and a poster size.
- Path to my branch: paste the path from your testing company's haplotree page, so even a very new
  branch shows every step.
- Fan chart: X-DNA view (only the ancestors who could have passed down your X) and Research gaps
  view (sourced, missing dates or places, no sources, end of the line).

Charts, reports and printing
- Clan heritage poster: your surname line under the clan name, motto, crest and tartan you choose.
- Family calendar: living relatives' birthdays and anniversaries, month by month.
- Scrapbook pages: a person's photos with captions, one, two, four or six to a page.
- Slideshow of a person's photos or an album.
- Type for reports: Book, Classic, Plain or Easy to read.
- A new wall chart starts as the traditional pedigree form.

Your tree and its safety
- A family record in plain text (and a GEDCOM copy) with every backup, readable without any program.
  Also File > Save a family record.
- If this drive is lost: your contact details written beside Gilded Roots on a USB drive
  (File > Your contact details).
- Photos, documents and recordings sorted into a folder for each person, then into Photos, Documents,
  Audio, Video and Research.
- Describe files as they are added: what each one is, the date, the place and who is in it.
- Data checker > Repair broken links. Find and replace turns names typed in CAPITALS into mixed case.

Research
- Research notepad: @ links to people, web links, print a page, send a line to a new source or the
  journal.
- Theories have a Next step that can become a to-do; Hypothesis is a new level of how sure a fact is.
- Copy a summary for an AI chat (right-click a person). Gilded Roots itself sends nothing.
- Search everything highlights the words that matched. Ditto works in notes (Cmd/Ctrl+D).

People and editing
- People tab: choose and order the columns, and type straight into names, dates and places.
- Pedigree: rest the pointer on a person to see a summary.
- Add husband or wife to a one-parent family. Names in Latin letters and as they sound (ROMN/FONE).

Moving from other programs
- Ancestral Quest files now bring in LDS ordinances (including sealings to parents and to spouse,
  with temples) and repositories.

Languages and looks
- New languages: Polish, Danish, Czech, Finnish, Hungarian, Russian and Ukrainian.
- Light, Dark and Automatic keep your colour scheme; sharper Leather and Parchment wallpapers;
  busy wallpapers no longer run through the text.
- Screen readers hear names for more buttons and charts.

Also
- Help > Send feedback: a bug report or idea with screenshots, opened as a GitHub issue only when
  you send it.
- Reset all settings keeps your contact details, second backup folder and new-version check.
- Code review: safer library versions, and a test that feeds 57,000 damaged files to every file reader.

Which file do I download?
- Windows: GildedRoots-Windows-Setup.exe (install, or portable on a USB drive)
- Mac: GildedRoots-Mac.dmg (every Mac, Apple chip or Intel; portable folder inside)
- Linux: GildedRoots-Linux.tar.gz (./install.sh, or the portable folder)
- README.pdf: how to open each one

The installers are not signed yet. Windows: More info > Run anyway. Mac: open the app once, click Done,
then System Settings > Privacy & Security > Open Anyway.

Full list of changes: CHANGELOG.md. How to use it: docs/USER_GUIDE.md.
```

## Release notes for 1.0.0 (paste into the release description)

```
Gilded Roots 1.0.0, the first public release.

A free, offline family history program for Windows, Mac and Linux, in the spirit of the classic desktop
genealogy programs. No account, no subscription, no advertising, nothing uploaded.

Highlights
- Import your tree from a GEDCOM file (PAF, Ancestry, FamilySearch, MyHeritage, RootsMagic, Legacy and
  others), or open a PAF 5 .paf file directly. Every import comes with a report of what came across.
- Pedigree, family, individual and descendant views; fan, hourglass and lifespan charts; reports and
  printable family group sheets.
- Sources and citations, research journal, to-do lists, places explorer, duplicate finder and data checker.
- Photos with face tagging, documents, a PDF viewer and recorded family stories.
- Offline map of where your family lived.
- DNA: ethnicity, match lists with a "How related?" guide, and Y-DNA / mtDNA with the direct line on the map.
- Printable blank forms: family group sheets, 4- and 5-generation pedigrees (plain or LDS) and census
  worksheets for the US, Canada and England and Wales.
- Tombstone calculator: a birth date from the age on a gravestone.
- Safe saving, daily backups, Family Tree Archives, and portable versions for a USB drive.

Which file do I download?
- Windows: GildedRoots-Windows-Setup.exe (install, or portable on a USB drive)
- Mac: GildedRoots-Mac.dmg (every Mac, Apple chip or Intel; portable folder inside)
- Linux: GildedRoots-Linux.tar.gz (./install.sh, or the portable folder)
- README.pdf: how to open each one
- To run from a USB drive: the matching "portable" file.

The installers are not signed. Windows: choose More info > Run anyway. Mac: open the app once, click Done at
the warning, then choose System Settings > Privacy & Security > Open Anyway (on macOS 14 or older,
right-click the app and choose Open).

Coming from PAF? A .paf file brings in names, births, deaths, marriages and family links. For christenings,
burials, LDS ordinances, notes and sources, export a GEDCOM from PAF (File > Export) and import that instead.

Full list of changes: CHANGELOG.md. How to use it: docs/USER_GUIDE.md.
```

## Changing the READMEs

The READMEs that ship with the downloads are PDFs, so they always open as a normal white page (a .txt file
shows white-on-black in dark mode). Edit the text versions, `packaging/DOWNLOAD-README.txt` and
`packaging/PORTABLE-README.txt`, then run `python3 tools/make_readme_pdf.py` (needs `pip install reportlab`)
and commit the new `packaging/README.pdf` and `packaging/PORTABLE-README.pdf` with them.
