# Changelog

Major work so far, in the order it was done.

## 1.6.0 (not released yet)
- **Rebuild a tree from a family record (last resort)** (File > Backups): when no backup and no GEDCOM file will open,
  Gilded Roots reads the plain-text "Family record <date>.txt" and makes a new tree from it: people with their ID
  numbers, events, dates and places, families, notes, sources, contact details and photos whose files are still
  there. File > Import takes a family record too. It reads records from 1.5, in every language offered, and saves a
  GEDCOM file of the rebuilt tree beside the record.
- **Clearer family records:** lines that run on are set further in, each source has a line of its own, and the list of
  sources shows the author and publication under each title, and the ID numbers of the people it is used for.
- **Family records hold the whole tree.** As each one is written it is read back and compared with the tree, and
  anything missing is added under "Other details", so whatever is added to the tree later is in it too: to-dos, the
  notepad, the journal, theories, letters, DNA results, albums, captions and the rest.
- **Family records hold more in their readable part:** the facts each source is about ({Birth | Residence 1900}), divorces and other family
  events, the sources of names and marriages, notes on births and deaths, which photo is the profile photo, bookmarks,
  groups and research files. All of it comes back when a tree is rebuilt.
- **Hold the chart still** stops dragging and pinching, but scrolling still moves over the chart, as far as its edges.
- **Printed pedigree and descendant charts:** long names stay inside their boxes (a little smaller if need be), and
  more of each place is shown.
- **Upright tree:** photos are shown whole and much larger instead of in a small oval, and children's names are no
  longer cut off. Round photos elsewhere are true circles, not squeezed.
- **Mac menu bar:** the View menu changes to "Back to the size it was before" like the one in the window, and the
  menus gained Backups, Back up now, Tree title, Find and replace, Special letters, Edit person, Find duplicates, Fit
  chart to window, Tree and Where my tree is kept.
- **More about each person** (Edit, on a person's page): married name, also known as, cause of death and physical
  description have boxes of their own, and there are ticks for **Never married** and **Don't warn me about this
  person**, for someone who looks wrong to the data checker but is right. The data checker lists them, to turn back on.
- **Family tab:** ages at marriage and death under the husband and wife, how many spouses there are, and, when LDS
  ordinances are turned on, a column of letters for the children's (B C I E P S).
- **People tab:** sort by several columns, one after the other (**Sort...**, or hold Shift and click titles). Empty cells
  always come last. 24 more columns to choose from, in groups: christening, burial, age and cause of death, occupation,
  spouses, marriage, children, LDS ordinances, contact details, and your own fact types.
- **Research notepad:** a yellow legal pad, a school notebook, cream paper or no paper. It is a look only.
- **Sticky notes:** stick a yellow, pink, blue or green note on a person, from the Notes section of their page or a
  right-click on any chart. It shows with their notes, and as a small mark on their cards in the charts. Notes can have
  bold, italic, headings, lists and checklists. **Tools > Research > Sticky notes** has them all, to write on and tick
  off, on a corkboard if you choose it, and the Home tab can show them too (**Customize Home**). A note can become a
  research to-do or a notepad page. They are in Search everything and the backups; reports and GEDCOM files leave them
  out unless you choose otherwise.
- **Fill in missing sex** (Tools): suggests male or female for everyone who has neither, from their marriages, the same
  first names elsewhere in the tree and a list of common names, with the reason beside each. Look them over, change or
  untick any, and fill in the rest in one go; Undo takes it back.
- **Marriage window** (Marriage... on the Family tab, a person's page, the Edit menu or a right click): everything
  about a couple in one place, with how the marriage ended, their sealing, other events, notes, sources and research
  to-dos. They had no children, and Keep the details of this marriage private, are ticks.
- **Parents window** (Parents...): every set of parents, how each is related, which is the main set, how sure the link
  is (proven, likely, challenged, disproven), the sealing, and a tick to leave the link out of private copies.
- **Notes and sources window** (Notes and sources...): a person's notes and sources, and those of each marriage.
- **Friends and neighbors chart** (Trees tab): the "FAN club" around a person: friends, witnesses, godparents and
  others you entered, neighbors on the same census page, and people at the same event, on the same page of another
  record or in the same photo. Each card says why it is there. Add a friend or neighbor from the chart, also someone
  who is not in the tree yet. It prints on one page.
- **Photos with a family record:** saving one offers to copy the photos and files beside it, so a tree rebuilt on
  another computer is complete. When rebuilding, the window says how many were found and lets you choose their folder.
- **Find missing photos and files** (File > Backups): for a tree whose files are somewhere else. It looks in the media
  folders of all your trees first. You are told when files are missing, and a picture whose file was put back later is
  shown again (it used to stay blank). Restore missing photos and recordings says at the top of the window what it did.
- **Sex from Ancestry files:** a sex with sources attached, as Ancestry writes it, was kept in the background and the
  person shown with none. It is read now, and trees already imported are put right when they are opened. A sex you
  chose yourself is left as it is.
- **Small fixes:** chart headings have Jr and Sr; facts with another program's own tag, such as _MISN, show a name
  (Mission); Open recent shows each tree's title; half brothers and half sisters are named as such; an expanded notepad
  fills the window.

## 1.5.2 (24 Dec 2026)
- **Keep living people private** now covers everyone who may be living: those marked living, and anyone born in the last
  110 years with no death entered. Before, only people marked living were left out of printouts, the family website and
  private copies, so a tree from another program (which rarely marks anyone) could show living relatives. The Print
  window, record forms and wall charts have the choice in front, and say so when the person themself counts as living.
  **If you have shared a family website or a private GEDCOM file, make it again with this version.**

## 1.5.1 (24 Dec 2026)
- **Ordinary window buttons:** the windows inside Gilded Roots have **minimize**, **expand** and **close** at the top
  right, in place of the arrow. An expanded window fills the program, and the same button (or a double click on its title)
  puts it back where it was. A minimized window waits as a small bar at the bottom left; click it, or choose the window
  from its menu again, to bring it back. Small windows that only ask something have just the close button, or none.
- **Back to the size it was before** (View): after filling the screen or using full screen, in any order, the window goes
  back to the size and place it had, also when Gilded Roots was opened already filling the screen, when it was filled
  or put back with a double click on its title, and after the text size was changed. Leaving full screen
  gives the window as it was before that. The Mac menu bar says the same as the menu in the window.
- **Each chart keeps its own size:** zooming the descendants no longer zooms the pedigree too.

## 1.5.0 (23 Dec 2026)
- **DNA certificate** (Reports > Forms, or **Certificate...** on the DNA tab): a framed certificate of a DNA result,
  to print and hang. For Y-DNA and mtDNA it names the haplogroup with a plain title ("R-L21, the Atlantic Isles
  line"), tells the story of that branch, draws the route it is thought to have taken out of Africa on an old-style
  map, lists the Y-STR markers or mtDNA mutations, and shows the father's or mother's line in your tree. For an
  ethnicity estimate it shows the regions on a map, as bars and as a ring. Five styles (Parchment and gold,
  Victorian, Georgian, Insular knotwork, Plain), landscape or portrait, Letter or A4. Very detailed haplogroups are
  told as the main branch they belong to, which can be chosen by hand.
- **If this drive is lost** (Settings > Tree, backups and microphone): your name, phone, email and a note,
  written as a plain text file, "IF FOUND - please contact the owner.txt", beside Gilded Roots on a portable copy
  and in the second backup folder, so whoever finds a lost USB drive can reach you without opening the program.
- The DNA certificate is headed **Father's Line**, **Mother's Line** or **Ancestral Origins**, and says the results
  are as reported by the testing company, rather than "certifying" them.
- **Media sorted by person from the start.** New trees, and trees brought in whole, keep each person's files in
  their own folder in the media folder, and inside it in **Photos**, **Documents**, **Audio**, **Video** and
  **Research** (files from the Research tab go with the people they are about). An older tree with files is asked
  once whether to sort them; Tools > Sort media into person folders is still there. Trees already sorted move their
  files into the new kind folders by themselves.
- **A family record in plain text with every backup.** Beside each backup (and in the second backup folder),
  "Family record <date>.txt" lists everyone in the tree, by surname, with their dates and places, events, parents,
  marriages, children, notes, sources and file names, each with an ID number to follow; it starts with the home
  person's ancestors as an Ahnentafel. A GEDCOM copy is written beside it. Readable in any text editor, so the
  family's history survives even if the program, the tree and its backups were all damaged. Also
  **File > Save a family record (plain text)...** at any time.
- **Polish**, **Danish**, **Czech**, **Finnish**, **Hungarian**, **Russian** and **Ukrainian** in View > Language.
- **Clan heritage poster** (Reports > Forms): the surname line from the earliest known ancestor down to you, under the
  clan name, motto, crest picture and tartan you choose. A branch not yet proven is joined by a dotted line marked
  "believed, not proven". The DNA certificate's five styles, Letter or A4, and poster size.
- A new **wall chart** starts as the traditional pedigree form.
- **Reset all settings** keeps the owner's contact details (for a lost drive) and the second backup folder.
- **Ancestral Quest** files now bring in LDS ordinances (baptism, confirmation, initiatory, endowment, sealing to
  parents and sealing to spouse, with dates, temples, statuses and the place of a baptism done in life) and repositories (name, address,
  phone, and which sources are kept there).
- File menu: **Your contact details (if this drive is lost)...** opens that setting straight away; Back up now is no longer listed twice (File and File > Backups). Reset all settings also keeps your choice about checking for new versions.
- Names typed in CAPITALS no longer lists names that are only initials (W J Wylie); scrapbook captions show a plain name instead of the file name; the summary for an AI chat leaves out Social Security style numbers copied from sources.
- Feedback screenshots are kept at the window's own size and show properly in the form; slideshow captions show a
  photo's name without ".png"; the People tab's Columns list lines up.
- **Help > Send feedback...**: a form for a bug report, a comment or idea, or a question, with pictures and a
  button that takes a screenshot of Gilded Roots. It can add the version and system and the recent problem log,
  shown first. Only opened by the user; the program sends nothing: the report opens as a new GitHub issue in the
  web browser, and the pictures are saved in a folder to drag in. "Copy the report" for email instead.
- CONTRIBUTING.md now explains how the program fits together and lists every source file.
- **Slideshow** of a person's photos (from the photo viewer or their Memories) or of an album: over the whole
  window, moving on by itself every 3 to 12 seconds, with arrow keys, Space to pause and Esc to close.
- **People tab: Edit cells** lets you type straight into names, dates and places, with Undo.
- **Family calendar** (Reports): month-by-month calendar pages of living relatives' birthdays (with ages) and
  wedding anniversaries (with years married), ready to print.
- **Scrapbook pages** (Reports): a person's photos with captions, dates and places, one, two, four or six to a page.
- **Type for reports**: Book (Georgia), Classic (Palatino), Plain (Helvetica or Arial) or Easy to read (Verdana),
  chosen in the print window or Settings.
- **Names in Latin letters and as they sound** (for Chinese, Japanese, Korean and other names): two extra boxes
  under the name, with the system used (pinyin, romaji, kana...), kept in GEDCOM as ROMN and FONE.
- wallchart.rs and dna.rs split into smaller files (wallfan.rs, wallwindow.rs, dnaview.rs); nothing changes on screen.
- **Names typed in CAPITALS** (Find and replace): HARWOOD becomes Harwood, McINTOSH becomes McIntosh, each one
  shown first with a tick, with Undo.
- **Repair broken links** (Data checker): finds links to people, families, sources, repositories or shared notes
  that are no longer in the tree, says what it found, and takes them out, with Undo.
- **People tab columns**: choose which columns to show and their order (Columns...).
- A family with one partner shows **Add husband... / Add wife...** in the empty place, keeping the children.
- Resting the pointer on a person in the **pedigree** shows a summary: dates and places, partners, children, sources.
- **Research notepad**: type @ and a name to link a person ("People on this page" opens them); send a line to a
  new source or to the research journal.
- **Hypothesis**, a new level for how sure a fact is: a working idea, not yet proven.
- **Theories** have a Next step, which "Make it a to-do" puts on each person's research to-do list.
- The automatic research log also notes each person added and each source cited.
- Sorting media into person folders puts files nothing uses yet into a **Family** folder.
- **Copy a summary for an AI chat** (right-click a person): what the tree says about them and their parents, with a
  request for research help, ready to paste into any AI chat you choose. Gilded Roots sends nothing; files, contact
  details and private note lines are left out.
- **Research notepad**: web addresses on a page are listed as links to open, and **Print page...**.
- **Ditto in notes**: Ctrl+D (Cmd+D on a Mac) in a note puts in the last line typed in a note.
- **Search everything** picks out the words that matched in each result.
- The **family record** written with each backup is in the language chosen in Settings.
- Fan chart: hover notes follow the pointer instead of covering the key; X-DNA's greyed names are easier to read;
  screen readers hear what the chart is and who is under the pointer.
- Screen readers (VoiceOver, Narrator, Orca) hear names for more of the drawn buttons: colour schemes and accent colours,
  the "+ Add father/mother/child" spaces and arrows on the charts, the marks for second marriages and other parents,
  Memories and album cards, Research cards, the person's picture and the Settings tabs.
- Code: gedcom.rs split into gedcom.rs, gedmerge.rs (bringing trees together) and gedcheck.rs (checking nothing is lost).
- The **DNA** tab's name is translated (ДНК, DNS, ADN).
- DNA certificate: a long region name prints whole in slightly smaller type, or ends in "…", instead of being cut
  off ("Northern Wales & North West Englan").
- **Automatic** (and pressing Light or Dark when it is already on) keeps the colour scheme; before, it fell back to
  plain charcoal, and Light afterwards to plain white.
- Code review: Clippy clean, safer versions of the JSON and web-address libraries (serde_json 1.0.157, url 2.5.9),
  and a test that feeds damaged Word, OpenDocument, Pages, RTF, email, Outlook, spreadsheet, recording, FASTA,
  Y-STR, ethnicity, Ancestral Quest and GEDCOM files to every reader (57,000 in a long run, none crashed).
- **The branch tree** (DNA certificate, second page): the main branches of the Y-DNA or mtDNA tree from Y-chromosome
  Adam or Mitochondrial Eve, colored by where each branch is most common today, with the way down to your branch drawn
  strong and starred, and every step of that way listed beside it. **Path to my branch** on the DNA tab takes the
  path copied from the testing company's haplotree page ("R-L23 > R-L51 > ... > R-BY63399"), so even a very new
  branch shows every step, and the certificate tells the story of the deepest main branch on the path (R-L21 rather
  than plain R). Without a path, a dotted line stands for the branches not entered.
- **X-DNA on the fan chart:** the X-DNA switch beside Half / 240° / Full circle colors only the ancestors who can
  have passed X-DNA down to the person (a man has his one X from his mother; a woman one from each parent, so a
  father's father never passes it), greys out the rest, and shows the share expected from each one when you point
  at them. Prints the same way.
- **Describe files as they are added:** adding photos, documents or recordings to someone opens a window for each
  file: what it is (photo, document, certificate, letter, newspaper clipping, record page, map, recording, video),
  a title, what it is about, the date and place, and who is in it (chosen from the tree; they then see it on their
  page too). Next and Previous go through several files, and "Use these details for the rest" fills in the others
  at once. The same window opens from **Details...** on a photo. Kept in GEDCOM files as _TYPE, _DATE, _PLAC and
  NOTE. It can be turned off in Settings > Tree, backups and microphone.
- **The Person page shows when and where** the person was born and died, under the years and sex beside the photo.
- The **Parents** and **Other name** headings on the Person page are translated.
- **The sample family no longer leaves files in your media folder.** Its pictures, and anything added while
  exploring it, now live in a folder of their own that goes away when you go back to your tree; sample pictures left
  in the media folder by older versions are taken out.
- **Research gaps on the fan chart:** the Research gaps switch beside X-DNA colors each ancestor by how well they
  are documented: green for sourced and complete, amber when birth or death dates or places are missing, rose when
  there are no sources at all. A red edge marks the end of a line, where no parents are entered, so the brick walls
  stand out. A key under the toolbar counts each kind; pointing at an ancestor says what is missing. Prints the same
  way, with the key along the bottom.
- **DNA certificate as a poster:** Size: Standard or Poster. A poster is 18 × 24 in with Letter paper chosen, or A2
  with A4: the same certificate (and branch tree page), made larger for a print shop and a standard poster frame.
- **Haplogroup stories and titles translated:** the certificate's story of each branch and its plain title ("the
  Atlantic Isles line") are now in all twelve finished languages, as are the event names brought in from Ancestral
  Quest files.
- **Appearance and Colors:**
  - Switching between Light and Dark (or Automatic doing it at sunset) keeps the look in the same family: Leaf Green
    and Sage go to Forest Green, Tan and Sepia to Brown, Sky Blue to Navy, Rose to Burgundy, Light Gray to Charcoal,
    Light Glass to Dark Glass, and back. Before, the dark side came back as whatever dark look had been used last
    (Leaf Green could turn blue), and a glass look put dark panels over the light backdrop, or the other way. A look
    of your own goes to the plain Gilded Roots background, keeping your accent color.
  - A scheme's own text color is darkened (or lightened) when a wallpaper under it would make it too faint.
  - Links and other text in the accent color stay readable when an accent from a dark look is carried over to a light
    one (the bright yellow of High contrast dark, say), and the other way.
  - Busy wallpapers, such as a tartan, are veiled more, and Light Glass is frosted more over them, so the pattern does
    not run through the text. A quiet texture is left as it was.
  - The lighter dark looks (Terracotta) keep their light text readable over a pale wallpaper.
  - A new check goes through every color scheme, light and dark, with each wallpaper, frosting and high contrast.
  - **Sharp Leather and Parchment wallpapers.** They were 1920-pixel pictures stretched over the screen, so on a
    Retina or 4K screen they looked soft. Each is now a fine grain that repeats without seams and a separate
    picture for the color and the large shapes (worn patches, darkened edges, spots), put together at the window's
    own size in screen pixels, so the grain is one pixel to one screen pixel on any screen. After the window is
    resized it is made again in the background. Both were redrawn from scratch (tools/make_wallpapers.py).
  - Your own wallpaper photos are kept at up to 3840 pixels (was 2560), enough for a 4K screen.
- **Pedigree:** scrolling over the Spouse & children and Siblings panel under the main card no longer moves the
  chart, even when its list has come to the end.

## 1.4.0 (17 December 2026)
- **DNA results look as the testing companies show them.** Ethnicity regions sit under the company's headings with a
  bar each, and "<2%" stays "less than"; FamilyTreeDNA's myOrigins file can be imported, and Ancestry's smaller regions
  (Devon & Somerset, Scottish Lowlands and the rest) have their own places on the map. Y-DNA markers come in all at once,
  up to 838 from a Big Y, arranged in FamilyTreeDNA's panels (markers starting FTY and unread ones were left out
  before). An mtDNA full-sequence (FASTA) file is compared with the reference sequence and shown as HVR1, HVR2 and
  coding-region tables of position, reference and result.
- DNA results are locked until you press **Edit**, like a person's page.
- The toolbar's **Home** button is now **Home person**, so it is not mistaken for the Home tab, and the toolbar's
  **Edit** button is gone: a person's page has its own.
- **Settings** pages fit without scrolling: the color schemes and glass moved to **Colors**, and the window uses more
  of a tall screen. The pictures behind the tabs are on **Appearance** only.
- The first-page picture of a Pages file, and other pictures in documents, are no longer stretched past their own
  size on sharp (Retina) screens, so they stay crisp; zoom in to see them bigger. Table columns in documents never
  break a word in two.
- Babies read "Under a year old then" and "About 1 year old then" in What to look for next.
- **Two new sliders for the picture behind the charts** (Settings > Appearance): **Blur** softens a busy photo, and **Cards on
  the charts** lets it show through the cards.
- **Moving around the charts** (Settings > Charts): make scrolling and pinching slower or faster, or **Hold the chart
  still** so the mouse and trackpad leave it alone. Also on the floating toolbar.
- **Wallpaper in the light looks** keeps the photo's own warmth instead of looking bleached, and on the Trees tab it
  shows in its own colors. In the dark looks it is the same brightness behind every chart and the toolbars.
- **Light** and **Dark** on the Trees tab's floating toolbar change the colors at once.
- **Files open inside Gilded Roots**: Word documents (old and new), Pages, RTF, text, OpenDocument, Excel and other
  spreadsheets, saved web pages, emails and pictures (TIFF scans too), as PDFs already did. Find words in them, make them
  bigger, turn pictures, or choose **Open in its own program**. The Research tab shows the file beside its details, and a
  double click on it, or on the list, opens it. Pages, Numbers and Keynote files can be kept now.
- **Recordings play inside Gilded Roots**, in a small player that stays open while you type out what is said. Many more
  kinds of sound files are known (AIFF, CAF, WMA and others), which were taken for documents and would not open.
- **Everything about a person in one place**: their Memories now also show the pictures of records on their sources,
  their family's photos and their research files, each marked with where it is kept. **From sources** and **Research**
  show only those.
- **Albums** on the Memories tab: named collections of photos, documents and recordings from any number of people, in
  your own order, with a picture on the front. Add to one with the **+** on any card, by choosing several, or by dropping
  files on it. Click a picture and go through the album with the arrow keys.
- **Censuses side by side** on a person's Research tab: one column for each census, with where they were, their age,
  relation to the head, marital status, occupation, birthplace, the reference and who of the family is on the same page.
  An age that does not fit the birth year, or a birthplace unlike the others, shows in orange. The censuses still to find
  are there too, with a Search button. It reads the census sources that genealogy websites put in a tree, such as
  "Census Place: ...; Roll: ...; Page: 4A". **Print** makes a page of it.
- **What to look for next** on a person's Research tab: the facts still missing, the censuses they should be in (with
  their age then, and who in the household is found already), and other records to try. Search FamilySearch, put it on
  the to-do list, or set it aside. Home and a new list, **Censuses to look for**, show them for all the ancestors.
- **Fixed:** after **Renumber people**, research files, theories and letters could point to the wrong person. Merging two
  people now keeps the second one's to-do list, research files, theories, letters, journal entries and DNA tests.
- **Jr, Sr, III** and the like now show wherever the name does: Home, Memories, the charts, lists and printouts.
- Columns made with tabs stand under each other when a document is shown, as do the tables of RTF files.
- Names and places too long for their box on a chart end in "..." instead of being cut through a letter.
- The toolbar buttons have names that screen readers can say and press.
- **Recordings show what is in them**: the picture the file holds, or else the shape of the sound, with how long it is.
  Beside their details, and in the player, come the title, who made it, the date and any words written down in the file,
  such as the transcript of an iPhone Voice Memo, to copy into the transcription.
- **Previews of the first page** of PDFs and documents wherever files are shown: Memories, a person's photos and
  documents, Research, and the pictures of a source's record.
- **Research files on a person's page**, under Research, with **+ Add files**. Files dropped on the window can be
  kept as research about the selected person.
- A picture behind the charts covers the wallpaper, and shows behind the fan chart too. **Let the wallpaper show
  through** (Settings) mixes the two.
- **Drag files in.** Drop files or a folder on the Research tab to keep them there; anywhere else you are asked
  whether they belong to the selected person or with your research files. Gilded Roots keeps its own copy.
  Folders inside folders come too, and a file that is already there is not added twice.
- **Searches look inside documents**: the words in PDFs, Word and OpenDocument files, spreadsheets, RTF, text and
  saved web pages, both on the Research tab and in Search everything. Scans have no words to find, so type out what they say.
  The Research tab shows the words it found under each file.

## 1.3.1
- **Pictures behind the charts** are faint, not bleached, at the lower end of the slider: they fade into the photo's own
  tone instead of into white.
- The Mac download, which was missing from 1.3.0.

## 1.3.0
- **Photo book** (Reports > Photo book): a coffee table book of one family, filled in from the tree and designed in
  a window of its own. Choose from 38 styles, from the monks of Iona to the 1950s and folk painting from where your family
  came from; add and remove pages from a library; click any words or photo to change them; add stickers; and leave
  pages to write in by hand. Memorial and baby books too. Three sizes, with covers (front, spine and back) set up for
  Lulu, Blurb, Mixam, IngramSpark, Amazon and your own printer. **How to make a book** explains the steps. Each book is saved beside its tree, in the **books**
  folder, and goes with backups and Family Tree Archives. Nothing is sent over the internet, and the book follows
  the privacy settings for living people and private notes.
- **Record forms as PDFs** (Reports): a pedigree chart, a family group record, and two portrait charts, filled in or empty,
  with or without portraits and LDS ordinances, and with numbered continuation charts.
- **Wall chart** (Reports > Wall chart): a family tree on one very large sheet, for a print shop's plotter or poster
  printer. Ancestors, descendants, both sides of a family, a couple, before and after, a fan, a wheel of descendants, a timeline of lives
  with world events, or a numbered pedigree form with lines to write in (or left quite empty to fill in by hand); sheets from 16 x 20 inches to
  A0, your own size, or a roll as long as the tree needs. Drag the tree to where it looks best, make it larger or smaller,
  and choose the title, border, colors, photos and look. The PDF is exactly the size of the sheet. It can also be
  saved as ordinary sheets to print at home and tape together.
- **Reports, lists and blank forms open in a window of their own** on Mac and Windows instead of the web browser, with
  buttons to print and to open the page in your browser. To always use the browser, choose it in Settings.
- **Help > Check for a new version** says whether there is a newer Gilded Roots and opens the download page. To be told
  without asking, turn on **Tell me when there is a new version** (Settings > Printing and privacy). It is off until you
  turn it on, sends nothing about you or your family, and installs nothing by itself.
- All the forms are together in **Reports > Forms**, and their previews are sharp, with **Look closer** for the small print.
- **A traditional pedigree wall chart**, evenly spaced with a place for everyone, that goes on from sheet to sheet for 15,
  30 or more generations, with boxes for LDS ordinances if you want them.
- **Pedigrees on screen go to 15 generations** (Classic, Photo cards and Compact). Past 8, 6 and 10 generations only people in
  your tree are shown, so the chart stays a size you can move around.
- The **fan chart** is easier to read with many generations: the outer rings are deeper, names are shortened to fit
  instead of running into each other, and zooming in enlarges it.
- **Photo book**: a ready-made **small book of about 10 pages**, **Print** straight from the
  book's window to your own printer, **Start over** beside Undo,
  and a choice of whose chapters are in the book.
- **DNA**: GEDmatch admixture tables can be pasted in, and the map no longer puts "Amerindian" in India or ancient
  peoples on today's map.
- **Printed forms and charts always fit their page**: a one-page form no longer runs on to a second, and a chart is turned
  whichever way makes it larger.
- **Pictures behind the charts** are no longer washed out: at the strongest setting you see the photo itself, with the
  lines and headings still easy to read.
- **Fan wall chart**: names round each ring are about the same size.
- **Portrait or landscape** for every record form and wall chart, **double-click** any preview to look closer at that
  spot, and **Start over** puts a wall chart back to the usual settings (and can be undone).
- Dates put on reports and backups are now the day where you are, not the day in London.
- **Wallpaper** (Settings > Appearance): your own photo, or one that comes with Gilded Roots, behind the whole window, as
  faint or strong as you like.
- **LDS ordinances on or off.** **Show LDS ordinances** in Settings now hides them everywhere in the program, and in
  reports and forms, not only the tab. Photo books have their own choice for each book, off until you turn it on.
  Family websites never include them. Nothing is deleted, and exports keep them.

## 1.2.2 (15 December 2026)

- **The map opens on the selected person** rather than everyone, with their places listed in order beside it, and
  follows along when someone else is selected.
- **Crowded pins share one circle** with the number of events in it; click it to zoom in until they come apart.
- **State abbreviations no longer land in other countries.** "Omaha, NE" was shown in Niger, "Boston, MA" in Morocco
  and "Denver, CO" in Colombia, because those letters are also country codes.
- **More old place names are found:** the American colonies ("Connecticut Colony, British Colonial America"), the
  Republic of Texas, territories, older state abbreviations (Penn., Calif.), and places written without commas.

## 1.2.1 (14 December 2026)

- **Quick jump as a command palette** (Ctrl/Cmd+K): finds every report and book, every list, every chart on the
  Trees tab, Advanced search, Settings, Back up now and the trees opened lately, typed in English or the language
  shown. The list of results is taller, so more show at once.
- **Register book and NGSQ book** (Reports): descendants in the two standard numbered styles, with generation
  numbers on names, the line back to the first person, and + for children carried forward.
- **Advanced search** (Search menu): find people by several things at once, such as born in Oregon between 1850 and
  1880 with no burial place; print the results or keep them as a group.
- **Bowtie chart** (Trees tab): a couple in the middle, his ancestors to the left and hers to the right.
- **Your own fact types:** "New fact type..." at the bottom of the fact type list makes up a type of your own
  (Apprenticeship, Ship's crew list...). It is kept with the tree and listed under "Your own", with types brought in
  from other programs; GEDCOM files carry them as custom events.
- **Places tidy-up** (Lists > Places): suggestions to fix spacing and commas, spell out US state codes, write the
  United States one way, and fill out shorter names from the one fuller name in the tree, each with Change or Skip,
  or Change all. **Use "..." for all** merges a group of spellings in one click.
- **Individual summary** (Reports, and the Print window): one person on a page or two: life events in date order with
  ages, parents, brothers and sisters, spouses and children, notes and sources.
- **Metaphone** beside Soundex (Tools > Soundex): a second sound-alike code that follows how letters are said, so it
  pairs surnames like Knight and Night or Philips and Filips. Matching surnames show which code matched.
- **Missing information** (Reports > Lists): for each person, what is not recorded yet (birth date or place, death,
  parents, sources), with totals at the top.
- Old menu names tidied in messages and tips: they now point to File > GEDCOM: import and export and the Trees tab.

## 1.2.0 (13 December 2026)

- **The Memories tab as a gallery**, like the genealogy websites: photos fill their tiles, **Group by person** can be
  turned off for one even grid, and **Size** picks small, medium or large tiles.
- **The Facts tab lists a person's life events in date order**, like Ancestry: year and age, what happened, date
  and place, notes and sources, with their marriages, and (Show family events) children born and deaths in the
  family. **The Timeline** shows the same down a line, like FamilySearch, with historical events between.
- **Double-click a person on a tree** to choose: start the tree with them (first generation) or open their page.
  "Always" choices skip the question; Settings > Charts brings it back.
- **The GEDCOM window says plainly what is import and what is export**, in two halves.
- **Find and replace across the whole tree** (Edit > Find and replace): notes, names, places and fact details, each
  match shown first. Change "USA" to "United States" in every place at once; renamed places keep their map pins.
- **Export part of the tree** (File > GEDCOM > Part of the tree): one person's ancestors, descendants, both or
  everyone connected, or a saved group, as GEDCOM 5.5.1, GEDCOM 7 or GEDZIP, with living people private if wanted.
- **A Kinship list** (Reports > Kinship list): everyone related to the home person and exactly how, nearest
  first, with in-laws at the end. Quick even for very big trees.
- **The chart picture behind the Family and Home tabs too**, if you like (Settings > Charts > Also behind), a
  little softer so the text stays easy to read.
- **The menus in the order other family history programs use:** File, Edit, View, Add, **Lists** (new: sources,
  places, memories, groups, historical events, the to-do list), Search, Reports, Tools, Help. Backups are on File,
  Find duplicates and merge on Edit, the home person, Back and Forward on Search, and the Relationship calculator
  with the other calculators. Add has Brother or sister.
- **Relationships as cards** on the Person page, like the pedigree's (photo, name, years), and **children as cards**
  on the Family tab like the couple, with the card text easier to read.
- **A tidier Family tab:** both sets of parents above the couple, the children stacked as full-width cards with
  their dates, places and families, and the Relationships side showing only what is not already on the left (no
  more parents or children listed twice).
- **Easier-to-read text on coloured backgrounds:** plain text is brightened (or darkened) whenever it would be too
  faint on the chosen colour scheme, and the Person list's IDs and empty "-" cells are no longer barely visible.
- **Family trees list:** File > Family trees shows each tree's title, how many people, its size and when it was last
  opened, newest first.
- **Reset all settings** at the bottom of Settings puts every setting back as it comes (asks first; your trees are
  not touched).
- **Fit the chart to the window** leaves a margin at the right instead of running off the edge, and re-centres the
  chart.
- **Swap husband and wife** asks before it swaps, so a stray click changes nothing.
- **Formatting in notes:** a toolbar for bold, italic, headings, bulleted and numbered lists and checklists in the
  research notepad, a person's notes and source notes (also Ctrl/Cmd+B and Ctrl/Cmd+I; lists carry on with Enter).
  Notes stay plain text with light marks, and show fully formatted on the Person page, in printouts and on the family
  website, where checklist boxes can be ticked.
- **Double-click on the Family tab** edits that person (or opens their page, or makes them the centre: Settings >
  Charts). One click still makes them the centre, and right-click offers every choice.
- **A different picture for each tab:** the Trees, Family and Home tabs can each have their own picture, or share one
  (Settings > Appearance or Charts > Pictures behind the tabs).
- Children on the Family tab are as wide as the husband's and wife's cards, without the long empty stretch.
- The About window and other small windows can be moved; they still open in the middle.
- **Arrange the Home tab:** fold any card to one line by clicking its title, drag cards by ☰ to reorder them or move
  them to the other column, and turn cards on or off with **Customize Home**. The layout is remembered. Hints and
  details on the Home cards are easier to read.
- **File > Open recent** goes straight back to a tree you opened lately (on a Mac, in the menu bar at the top of
  the screen too), and the Family trees window shows when each tree was last opened.
- **Swap husband and wife** on a family entered the wrong way round (Family tab, or Edit > Swap husband and wife).
  Each child keeps how they are related to each parent; Undo puts it back.
- **More shortcuts, as in other family history programs:** Ctrl/Cmd+E edit; Ctrl/Cmd+Shift+C, S or P add a child,
  spouse or parent; Alt+Left and Alt+Right back and forward; Space starts the tree with the highlighted person.
- **No empty boxes on the Facts tab**: Other names and Contact details only appear when the person has some.
  **+ Add to Facts** adds one when it's needed, and goes straight to it.
- **Photos never show as broken** when their small preview copies are missing (after a restore or a move): the photo
  itself is shown instead.

## 1.1.0 (12 December 2026)

- **New names:** the Individual tab is now **Person**, Pedigree is **Trees** (it holds Pedigree, Descendants, Fan
  chart and Hourglass) and People is **Person list**.
- **The Hourglass goes back up to 8 generations** (it stopped at 5), each ancestor taking only the room their own
  known ancestors need, so it stays compact. Its printout lists every ancestor shown.
- **Person tabs in a new order:** Facts, Sources, Memories, Timeline, Notes, Research, and **Ordinances**, a tab of its
  own for LDS ordinances, turned on in Settings > Names and dates.
- **Recent people and bookmarks on the Home tab**: the people you looked at, newest first (Show more for up to 30),
  and a Bookmarks card. The trail line above the chart and the Recent and Bookmarks buttons are gone; the chart gets
  their room.
- **A picture behind the charts** (Settings > Charts): a family home, a landscape or an old document, faded softly
  behind every chart on the Trees tab, as faint or strong as you like.
- **Options on the floating toolbar**: turn the spouses and children, and the brothers and sisters, under the main
  person on or off; small marks on cards for **more than one marriage** and **other parents** (click to choose which
  parents the chart shows); light or dark; and **full screen with just the chart** (Esc to come back).
- **A tidier Tools menu**: **Research** as a list at the top (research files, theories and evidence, letters, the
  to-do list, journal and notepad, sources, historical events and website searches), then the calculators and
  checks, then the tree, with the six backup items together under **Backups**. Reports keeps its own menu. Both can
  also open as a window that stays open while you work.
- **Father's line, Mother's line and First ancestor** on the Trees tab. The lines show one generation per row, each
  ancestor beside their partner, labelled Father, Father's father and so on. First ancestor starts from the furthest
  back on the father's (or mother's) line and comes down to this person, with brothers and sisters at each step.
- **Choose the tree** from the floating toolbar (its new top button) or **View > Tree**: pedigree across or upright,
  fan chart, hourglass, descendants, first ancestor, father's or mother's line.
- **A title for each tree** (File > Tree title): "McIntosh Family Tree" shows in the window's title bar
  (Gilded Roots - McIntosh Family Tree) and on the Home tab.
- **The Print window has the paper** (US Letter or A4) beside Keep living people private; File > Print opens it.
- **The Home tab** adds "Your tree at a glance" (people, families, places, sources, photos, generations back) and
  "Things to check" (what the data checker finds, people with no source yet).
- **Tidier code, nothing you'll see:** the file that drew every menu, window and action (update.rs, 2,360 lines)
  is split into a dozen files by job, and the Person page's into six. A few places that could stop the program
  (a person or photo removed by Undo while still open) now carry on quietly instead.

## 1.0.10 (4 December 2026, not released on its own: everything here is in 1.1.0)

- **Windows: Gilded Roots opens on more PCs.** The Microsoft runtime it needs (VCRUNTIME140.dll) is built into the
  program, so nothing extra has to be installed. If a PC's graphics can't open the window the usual way (OpenGL),
  Gilded Roots starts again by itself in a second graphics mode (DirectX 12 on Windows) and keeps using it.
- **No more vanishing without a word.** If Gilded Roots can't open, or has to stop, it says so in a message, and
  the details are saved in "Startup problems.txt" in its data folder.
- **Descendants is on the Pedigree tab**, with Pedigree, Fan chart and Hourglass, so there is one tab for charts.
- **No more Select and Hand**: dragging anywhere on a chart moves it, and a click on a person still goes to them.
- **One place for each thing**: the zoom is on the floating toolbar (or the tab toolbar when that is off), Print on the
  main toolbar, and Settings in Edit (and the Gilded Roots menu on a Mac). View no longer repeats the Settings
  pages.
- **Children are always in order of birth**, everywhere, so the order buttons and Sort children are gone. A child
  with no date stays after the brother or sister they followed.
- **Spouse & children and Siblings** under a pedigree card are even rows, like a menu.
- **A Print window**: Print (main toolbar, floating toolbar, File menu or Ctrl/Cmd+P) lists the charts, sheets and
  reports for the person you are on, with the one on the tab you are on already chosen, and opens it ready to print
  or save as a PDF. It works from every tab, the Home tab too.
- **The floating toolbar** has the home person and Print again.
- **A shorter main toolbar**: Back, Forward and Redo are gone (the Trail and Recent do the job of Back; Redo stays in
  the Edit menu). Undo stays, so a mistake is always one click from being taken back.
- **The Individual page's tabs look like folder tabs**, so it is plain they are tabs.
- **The Memories tab is in family order**: under each person's name, the home person first, then their parents,
  grandparents and further back (marked Father, Grandmother and so on), then everyone else.
- **Glass looks**: their choices sit beside the glass swatches, and Transparent window has a Restart now button, as
  a window can only be made see-through when it opens. Back to the Gilded Roots look is at the top of Appearance.
- **Fewer, plainer colour schemes**: 25 instead of 41, named by their colours, all on show at once under Light, Dark
  and Glass.

## 1.0.9 (26 November 2026)

- **The Charts tab is folded into Pedigree**: the Pedigree tab has Pedigree, Fan chart and Hourglass views, as on
  FamilySearch; Family lifespans moved to a person's Timeline tab.
- **Facts and Timeline apart**, as on FamilySearch and Ancestry: Facts has the vital facts and other names on the
  left and events on the right; the Timeline tab shows their life or the family's lifespans.
- **Merge and delete** moved from a tab to a **More...** menu next to Edit.
- **Home person** is chosen from **File → Home person...** (and Tools), no longer from a toolbar button or a right-click.
- The **Parents, Siblings, Partners and Children** buttons above the charts are gone (the panel under the main card
  and the Relationships panel list them).
- **Show all** in the panel under the main card lets a long list of siblings run to its full length.
- **Frosting** for the glass looks: from clear glass to milky, nearly solid panels.
- **A new icon**: a gold and silver GR with a tree, on green, for the app, the Dock, the taskbar and the installers.
- **Memories on a person's page** are cards in a grid, like the Memories tab; every card has a remove button (×) on it, so nothing has to be opened first, and **Choose several...** removes many together. Research files moved to the Research tab.
- **The family panel under the main card** stays the card's width (it never crosses the lines), names that are too long are shortened, and a long list scrolls inside its part.
- **Tabs on the Individual page**: Facts, Timeline, Memories, Sources, Notes, Research and Merge and delete, each
  in a box. Facts has the vital facts, other names, events (and contact details for the living, and LDS ordinances
  when chosen) on the left and the timeline on the right. Relationships stay on the right. (The panels and layouts
  this replaces are gone.)
- **Click the photo by the name** to add or change a person's picture.
- **Charts on a canvas, as on the genealogy websites**: the pedigree, descendants, fan and hourglass charts fill the
  window; drag any empty part (or anywhere with the Hand) or scroll to move them. They start at the left, centred top
  to bottom.
- **A floating toolbar** down the left of the charts (Select, Hand, Centre, home person, zoom, fit, print); on or off
  in View or Settings → Toolbars.
- **Spouse & children and Siblings** are a panel fastened under the main person's card, both open at first.
- **Photo cards is the starting style**, and its last generation is a slim card, so the chart is compact.
- **File → GEDCOM: import and export...**: one window with every way in and out.
- **A tidier View menu**: Go to tab, the floating toolbar, the Settings pages, **Fill the screen (keep the menu
  bar)** and Full screen.
- **Settings like a desktop program's preferences**: titled panels that fit without scrolling, new Colours and Text
  and readability pages, a Done button, and **Back to the Gilded Roots look**; the **Gilded Roots** scheme group holds
  the look it comes with.
- **Glass is plain and neutral** now, with **A splash of colour** (the accent colour) and a **Transparent window** to
  choose. Scheme groups renamed: Greens, Retro screens and Traditional.
- The trail of people visited shows on the Pedigree tab only.
- Windows open in the middle of the program, and can then be moved.
- **The Mac menu bar**: on a Mac, Gilded Roots now fills the menu bar at the top of the screen like any Mac
  program, with Gilded Roots, File, Edit, View, Window and Help menus (About, Settings ⌘, Print ⌘P, Close
  Window ⌘W, Hide, Quit, each tab, full screen and the user guide). The menus inside the window stay as they are.
- **The hand tool moves the chart even when it fits in the window**, and the chart stays where you put it.
- **Spouse & children and Siblings stay open** under the main person until clicked again.
- **Classic pedigree shows names only**, without the picture box (Photo cards has the pictures).
- **The colour band shows on every generation**: a father's or mother's place gives the colour when a person's sex
  is not recorded.
- **Gold is the new starting colour** in place of the blue (people still on the old blue get the gold once; a
  colour someone chose stays).
- **Light, Dark or Automatic** in Settings > Appearance: Automatic follows the computer's own setting.
- **One place for appearance**: the separate Appearance window is now the Appearance page of Settings, with the
  custom colour pickers; the colour schemes are shown by group, so the Glass looks are easy to find.
- **Slimmer title bars** on Gilded Roots' own windows, closer to a Mac's, and a little space between a chart's
  toolbar and the chart.

## 1.0.8 (25 November 2026)

**Ancestral Quest**

- **Open Ancestral Quest databases directly** (File > Import tree..., or Import an existing family tree): .aq files
  and Ancestral Quest's .aqz backups, without needing Ancestral Quest. Names, births, christenings, deaths and
  burials with places, "abt", "bef", "aft" and "between" dates, occupations, immigration and the other events,
  notes, sources with the page cited, photo links, marriages, divorces and children in their order all come
  across, through the usual Import options window and report. LDS ordinances, repositories and addresses are not
  read yet; export a GEDCOM from Ancestral Quest for those.

**Pedigree styles**

- **A Style list above the pedigree:** Classic (as before), **Photo cards** (photo, name, years and birthplace),
  **Couple cards** (one card per couple with their marriage and a Children list to jump to), **Upright tree**
  (ancestors rising above the chosen person and spouse, children underneath) and **Compact** (names only, up to
  10 generations). **Colours:** plain, men and women, or father's and mother's side. Remembered.

**The Home tab**

- **A Home tab the program opens on** (can be turned off): the home person, recent people, "On this day" in the
  family (births, marriages and deaths, with how many years ago), the research to-do list, what to look for next
  (ends of the line and people with no sources), the changes made since opening, and the last backup with a
  Back up now button.

**Files, sharing and the look**

- **GEDCOM 7 and GEDZIP.** File > Export GEDCOM 7 writes a GEDCOM 7 file (photos in a folder beside it) or a GEDZIP
  (.gdz: one file with the GEDCOM 7 file and every photo and document), each with everything or with living
  people private. GEDCOM 7 files and GEDZIP files can be imported, photos and all. Everything a 5.5.1 export
  keeps survives the trip to GEDCOM 7 and back.
- **Password-locked archives.** File > Save Family Tree Archive can lock the archive with a password (AES-256,
  readable by 7-Zip, Keka and 7z too). Opening a locked archive asks for the password.
- **Family website.** File > Make a family website makes a folder of linked web pages (front page with search and
  surnames, a page per person with photo, facts, family, notes, photos and sources) that works from a USB stick
  with no internet. Living people and private notes are always left out.
- **Glass looks and more colour schemes.** Glass, Dark Glass, Ocean Glass and Steel Glass (see-through panels and
  frosted windows over a soft coloured backdrop), plus Console, Archive, Amber Screen and Pioneer from Ship's Log and
  Paper and Classic from Family Keeper and PAF Classic.
- **Easier to see and to use.** New High contrast light and dark, Sepia and Old Photograph colour schemes; a High
  contrast switch (outlines on every button, box and chart card); colour-blind friendly chart colours (blue and
  orange); an outline that shows where the keyboard is after pressing Tab; screen readers read the people on the
  charts by name.
- **Charts that stand out.** Every tree chart now sits on its own backdrop, with the people on solid cards with
  rounded corners and a soft shadow: mid-grey cards on near-black in dark mode, white cards on a soft grey in
  light mode. A new **Colour band** switch puts a thin blue or pink band (or the two sides' colours) across the
  top of each card.

## 1.0.7 (24 November 2026)

**Research**

- **A Research tab** for your own research files: archived emails, scanned notes and letters, recordings, PDFs,
  documents, spreadsheets and saved web pages, kept with the tree. Add files one by one or a whole folder at once.
- **Emails are read in the program:** .eml files, whole .mbox mailboxes (Gmail's Google Takeout, Apple Mail's Export
  Mailbox) split into one item per email, and Outlook .msg files. Attachments are kept (but never programs), and one
  can become an item of its own.
- Each item can be **tagged, searched, linked** to the people, facts and families it is about, and given a
  **transcription**. Choose the source it is evidence for and **cite it** on a fact in one click, with the file
  attached.
- A person's Memories panel lists their research files. Adding research files is noted in the research journal.
- **A research notepad** (Tools > Research notepad, or F10): dated pages that float over the program, saved as you
  type, with a button to send a line to the selected person's notes or to-do list.
- **Theories:** a question you are working on, with evidence for and against (each can point to a research file
  or source), how sure you are, and your conclusion.
- **Letters:** a log of the letters and emails sent to archives and relatives, with what is still waiting for a
  reply and a day to write again.
- **The research journal fills itself in** (can be turned off in Settings): research files added, citations made
  from Research, website searches, imports and merges.
- **Search everything** (Search menu, Cmd/Ctrl+Shift+F): one search through names, facts, places, notes, to-do
  lists, citations, sources, stories, captions, research files, the notepad and the journal, grouped by person.
- Fixed: on Windows and Linux, Ctrl+F could switch to full screen instead of opening Find.

**At home on a Mac and on Linux**

- **Easier to read:** selected tabs, buttons, list rows and selected text now always have a strong contrast with
  their background, in every colour scheme (the selection colour is softened when the accent is too dark or too
  close to the text colour).
- **Settings window:** Edit > Settings... (Cmd+, on a Mac, Ctrl+, elsewhere) gathers the choices that were spread
  over the menus: appearance, font, language, names and dates, charts, toolbars, printing and privacy, the tree,
  backups and the microphone.
- **The computer's own font:** San Francisco on a Mac, Segoe UI on Windows, the desktop's font on Linux, with the
  program's own font still there for symbols. Settings can switch back to the built-in font.
- **Shortcuts in the menus,** on the right and written the computer's way (⌘Z on a Mac, Ctrl+Z elsewhere; Strg in
  German). New: Cmd/Ctrl+P prints what the tab shows; Quit Gilded Roots with Cmd+Q (Mac) or Ctrl+Q (Linux).
- **Tidier spacing:** roomier buttons, menus and windows.
- **Linux:** the window now matches its desktop entry, so the dock shows the Gilded Roots icon.

**Help and the guided tour**

- **Tutorials and a guided tour** (Help > Tutorials, and on the welcome screen): seven short lessons on the sample
  family: finding your way around, adding relatives, changing facts, photos and documents, charts and
  printing, the map, and starting your own tree. A card says what to do, a gold outline shows which
  button to press, and each step moves on by itself once it is done. Finished lessons are ticked.
  Help > Tutorials lists every lesson, so any one can be started straight from the menu, and opens
  the guide's step-by-step chapter for a first tree. Nothing is saved, and the tour is translated
  into all nine languages.
- **A new User guide:** rewritten and put in order, in eight parts (Getting started, Everyday work,
  Photos, stories and documents, Charts, printing and reports, Research tools, Sharing and keeping
  safe, Making it yours, About). New chapters: installing, the screen at a glance, **Your first family tree,
  step by step**, keeping your tree safe, and language. Pictures of the program, "See also" links
  between chapters, and numbered steps.
- The guide window lists the parts and chapters down the side; click one to go straight to it.
  Search still keeps only the chapters that mention a word. Bold words and lists now show properly.
- "Tag faces" in the photo window is now translated.

## 1.0.6 (23 November 2026)

- **Languages:** View > Language puts the whole program into English, German, Spanish, French,
  Italian, Dutch, Norwegian, Brazilian Portuguese or Swedish, each listed in its own words. It
  changes at once and is remembered. Menus, buttons, tabs, toolbars, windows, tooltips and messages
  are all translated. (Census forms stay in English, as they copy the real forms.) More languages
  are prepared and will follow in a later version.
- Japanese, Chinese and Korean letters in names now show, using the fonts that come with the
  computer.

## 1.0.5 (13 November 2026)

- **Toolbars:** a main toolbar under the menus (Back, Forward, Home, Add person, Edit, Find, Quick jump, Undo, Redo,
  Print, Back up now) and a toolbar for each tab with its own buttons (Family: add father, mother, spouse, child,
  sibling, sort children, family group sheet; Pedigree and Descendants: zoom, fit, make home person, print;
  Individual: edit, add files, story, recording, family book; Memories; Charts; People; Map). Buttons have small
  pictures of our own, with the name and shortcut on hover. Right-click a toolbar for words on or off, large buttons
  and which buttons to show; View > Show main toolbar / Show tab toolbars turn each on or off.
- **Import options:** choosing a file to import now reads it first and shows what is in it (people, families,
  sources, notes, events, photos and links, LDS ordinances, living people, research tasks, the program it came from),
  then lets you choose: add to your tree, replace it, or make **a new tree of its own**; everyone, or a person's
  ancestors and/or descendants, with or without living people; and what to include (notes, sources, photo files,
  photo links, LDS ordinances, contact details, research tasks, other programs' details), plus opening the Places
  window afterwards. Choices are remembered; the file is never changed; the import report follows.
- **Memories, together:** the Gallery and Memories tabs are now one **Memories** tab, with filters for All, Photos,
  Documents, Stories, Recordings and Notes (with counts), **Show by person** (grouped under each person's name), and
  **Not linked to anyone** (files in the media folder nobody uses, to add to the selected person or move out). The
  last filter is remembered. Ctrl/Cmd+5 opens Memories and Ctrl/Cmd+9 opens DNA.
- **Memories on each person's page:** the Individual page's "Photos and recordings" section is now **Memories**,
  with the same filters, photos as pictures and the rest as a list, and one **+ Add** for any kind of file, a written
  story or a spoken story.
- **Media folders sorted by person:** Tools > **Sort media into person folders...** puts each file in a folder named
  after its person ("Harwood, Thomas James (9)"), with "Shared" for files on several people or a couple and
  "Sources" for files only a source uses. It lists every move first, and keeps the folders sorted afterwards (new
  files, renamed people, a file added to a second person). Files are only moved, never deleted; the backup copy is
  sorted too; the tree file does not change, so Undo, backups, archives and older versions keep working.
- **Notes can be removed from Memories:** in Select mode, notes can now be ticked (click the card or its box) and
  removed along with photos and files; this clears that person's Notes box, and Undo (Ctrl+Z) brings it back.
  Opening the "Remove selected" box is also quicker on a big tree.
- **Big trees are fast.** Tested with a made-up tree of 100,000 people:
  - Clicking and typing no longer pause while the tree is saved: saving now happens in the background, at most
    every couple of seconds, and only when something actually changed (before, every click saved the whole tree).
  - The People, Map and Memories tabs and the Find list redraw in a few hundredths of a second instead of up to a
    second: their lists are worked out once and kept until the tree changes, and only the rows in view are drawn.
  - Finding parents, partners and children no longer reads every family in the tree each time.
  - Find duplicates is about 15 times quicker (same results).
  - The saved tree file is about a third of the size (empty fields are left out), so opening and saving are quicker.
    Older files open as before.

## 1.0.4 (12 November 2026)

- **LDS ordinances panel** on the Individual page: baptism, confirmation, initiatory, endowment, sealing to
  each set of parents and to each spouse, with date, temple (chosen from a searchable list of temple codes,
  including PAF's older two-letter codes) and status. Read from and written to GEDCOM files as PAF does.
- **Reorder children and spouses** in the Family view (^ v for children, < > for spouses), and **Sort children
  by birth**. Spouse order is kept in GEDCOM files and read from PAF and other programs' files.
- **Find by ID number** (also finds the old number after renumbering) and **Find a couple** (Search menu and the
  Find window); a number typed in quick jump finds that ID first.
- **Ditto:** Ctrl+D (Cmd+D) in an empty date or place box fills in the last date or place typed.
- **Special letters** window (Edit menu): accented letters and symbols, put straight into the box being typed in.
- **Groups (focus and filter)** (Search menu): named sets of people kept with the tree, built by relationship
  (ancestors, descendants, everyone connected, with spouses and brothers and sisters, any number of generations)
  and by what is recorded (for example "Birthplace contains Idaho", "Born before 1900", "Has no sources"). A group
  can be shown in the People tab, printed as a list, exported as a GEDCOM file of only those people, or copied into
  a new tree. Right-click anyone to add them to a group.
- **Ancestor book** and **Descendant book** (Reports menu): the family written out as numbered paragraphs, generation
  by generation, with an index of names.
- **Ready-made lists** (Reports → Lists): everyone alphabetically, marriages, end-of-line ancestors, people linked to
  nobody, missing LDS ordinances, contact details and possible duplicates.
- **A4 paper** for every printout (Reports → Paper), as well as US Letter.
- **Source templates**: fill in a few boxes for a census, certificate, newspaper item, book, website and more, and
  the source's title, author and publication details are written out for you.
- **Pictures on citations**: attach a scan of the record itself to a citation; kept in GEDCOM files.
- **Find and replace in notes** (Edit menu), with every match shown first; **note tags** ("Military: ",
  "Research: "...); lines starting with **~** are private and left off printouts and private copies.
- **Date calculator**, **Soundex** and **Search websites for this person** (FamilySearch, Find a Grave, WikiTree,
  Ancestry, Google) in the Tools menu.
- **Contact details** for living relatives: address, phone, email and web page, kept in GEDCOM files and left out
  of private copies.

## 1.0.3 (9 November 2026)

- Pedigree and descendant charts: a **Select / Hand** choice on the toolbar. With the hand on, drag anywhere on the
  chart to move it around, without selecting anyone by accident. **H** switches between the two, and the choice is
  remembered.
- **Home person kept with each tree.** Importing a GEDCOM file keeps its home person (the person the file marks as
  home, or else the first person in the file, as PAF, Ancestry and FamilySearch do), and exported files list the home
  person first and name them in the header (`1 _HOME`), so re-importing keeps them. Each tree now has its own home
  person; a home person chosen in an older version moves into the tree that was open. Trees open at their home person.
- **Tools → Renumber people:** new ID numbers 1, 2, 3... for everyone and for families, in family order from the
  home person, the present order, or alphabetical; preview first, Undo afterwards, and each person keeps an **Old ID**.
- **Map:** opens on everyone's places, and never zooms closer than about a continent when fitting the pins (one or two
  pins no longer fill the screen). Switching between This person, Ancestors, Descendants and Everyone now fits the
  newly chosen pins rather than the previous ones.
- **Gallery and Memories:** when removing items, files nobody else uses can also be taken out of the media folder
  (moved to a **Removed files** folder, not deleted), and **Remove online links...** takes off every link to a photo
  stored on Ancestry, MyHeritage or a similar site in one go.
- The sample family's home person is Emily Rose Harwood. Exported GEDCOM headers carry the program's real version.
- Behind the scenes: the program's largest file was split into smaller files by topic, to make it easier to work
  on. Nothing changes in how the program works.

## 1.0.2 (7 November 2026)

- Colours: 25 colour schemes in five groups (tree pictures, genealogy sites, earth tones, popular colours and
  neutrals), under View > Colours > Colour schemes and in the Appearance window. A scheme sets the background,
  accent and text colour together; the swatches still change each one on its own.

## 1.0.1 (6 November 2026)

- Downloads: one per system, plus a README. Windows: one installer that installs on the computer or sets up a
  portable copy on a USB drive. Mac: one app for both Apple chip and Intel Macs, with a portable folder in the
  dmg. Linux: a tar.gz with `install.sh` (for this user, no password) and a portable folder, built to run on
  older Linux versions too. The README is a PDF, so it always opens as a normal white page, even in dark mode.
- Gallery: new photos show their preview straight away, always open in the built-in viewer, and several can be
  selected and removed at once (Undo brings them back).
- Fan chart: no more faint stripes across the coloured sections.
- DNA: pasting an ethnicity estimate with a dash, accent or non-breaking space before the number no longer
  closes the program.
- Safety: a tree or archive from someone else can no longer point the program at files outside the media
  folder; archives unpack only photos, documents and recordings; web links open only for web addresses.

## 1.0.0

### Foundation
- Native Rust/egui app for Windows, macOS and Linux with dark/grey theme, pedigree, family and descendant
  views, search, undo/redo, photos, documents and recorded stories.
- Installers built in the cloud by a GitHub workflow (Windows `.exe`, macOS `.dmg` for both chip types,
  Linux `.deb`).

### Priority 1: Data safety
- Atomic saves (temp file, flush, read back, swap), previous version kept as `tree.json.prev`.
- Damaged files are never overwritten; they are renamed and the newest readable copy is loaded.
- Daily backups kept 14 days with checksums; photos and recordings mirrored to `backups/media`.
- Visible data folder in Documents, relocation setting, portable mode, and a cloud-sync warning.
- Save-failure banner and "NOT SAVED" status; recovery test suite.

### Priority 2: GEDCOM interchange
- Reader for GEDCOM 5.5 / 5.5.1 with UTF-8, UTF-16, ANSEL and Windows ANSI.
- Lossless "raw" storage of anything without a field; export writes it back.
- Import report and read-back check on every export; living-people-private export.
- Non-GEDCOM file detection, JSON tree import, and tested against real-world files from many programs.

### Priority 3: Sources and citations
- Reusable source records, repositories, and per-claim citations (page, quality, transcription, URL,
  access date) on people, events and families.
- Sources manager with usage list and merge; bibliography report; GEDCOM round trip.

### Priority 4: Safer merging
- Side-by-side review screen, conflicting facts, warnings, explicit confirmation; no silent merges.
- Merge by person ID, "Find duplicates", and import with "Add to my tree" confirmation per candidate.
- Safety backup before changes, and undo.

### Priority 5: Family relationship model
- Multiple sets of parents; per-parent relationship (biological, adopted, step, foster, guardian, sealed).
- Preferred parents for the chart; partnership kinds; non-traditional and same-sex couples supported.
- Derived step/half relatives; associations (guardian, godparent, foster carer...); relationship finder.
- Data checker rules for biological-parent conflicts, ancestry loops and duplicate partnerships.
- GEDCOM round trip of all of the above; data format upgraded to version 4 with automatic migration.

### Priority 6: Large-tree navigation and speed
- Fit-to-window, zoom down to 25%, home person, navigation trail, stronger selected/highlighted styling.
- Parents / Siblings / Partners / Children menus (including adoptive, step, foster and half relatives) and
  keyboard navigation (arrow keys, Home).
- Performance work tested with generated trees of 1,000, 5,000 and 20,000 people: the data checker went from
  24 s to 0.06 s, the duplicate finder from 14 s to 0.3 s and the descendants layout from 0.4 s to 7 ms at 20,000.
  Charts use lookup tables and the descendants chart only draws what is on screen.
- New automated tests: index results match the old scans, large trees stay fast, navigation helpers.

### Safer editing and a fuller Add window
- The Individual page opens locked; Edit unlocks it, Save keeps changes and Cancel restores the person exactly.
  Leaving a person or tab with unsaved changes asks to Save, Discard or Keep editing.
- The Add person window now takes sex, birth, death, burial, living status and notes.
- "Home person" and "Show these parents on the chart" moved out of the menu bar to right-click menus, the
  person page and the Parents button above the chart.

### Family tab redesign
- Compact person cards with portraits, a tighter children table with a Parent link column, and a Relationships
  panel (parents, siblings, partners and children, other relationships) beside the family. Less wasted space.

### Dockable panels on the Individual page
- Core facts and timeline on the left; Relationships, Events, Sources, Notes, Other names, Photos and
  recordings, and Merge and delete as panels on the right. Show/hide, reorder, fold, resize, pop out into
  floating windows, and a remembered layout with Reset layout.

### Descendants chart
- A person's partner(s) now appear on a second line inside the box (on screen and in the printed chart), so they no longer run off the edge.

### Pedigree actions and Gallery
- Pedigree boxes show a portrait or initial and a "..." menu: open individual page, view their tree (ancestors,
  descendants, family), quick edit, add a relative (father, mother, other parents, sibling, spouse, child).
- Generation 1 has "Spouse & children" and "Siblings" drop-downs; descendants chart shares the right-click menu.
- New Gallery tab with every photo in the tree, filter by name or caption.
- Locked Individual page now shows a readable profile (portrait, large name, filled-in facts, clickable relatives)
  instead of greyed-out boxes.
- "Load sample data" and "Start empty" removed from Tools (still offered on first run).

### Ancestry import fixes and home person
- Ancestry media details (FORM with TYPE, size, width, height) are now kept on export; web-link photos show
  "Open online" and appear in the Gallery; the import report explains that Ancestry files carry links, not pictures.
- Dates written as "FEB 8 1891", "13 SEPTEMBER, 1713" or "1864-01-30" were already tidied on import but were
  wrongly listed as lost in the report; fixed.
- Home person is now chosen in Tools > Home person... (search the tree), instead of a button on the Individual page.

### Help and clicking
- F1 (and Help > User guide) opens the user guide inside the program, with search.
- Double-click now allows half a second between clicks (was 0.3 s), so it works with a normal Mac mouse speed.

### Photo fixes
- Profile pictures showed an error when the data folder name has a space ("Gilded Roots"); fixed.
- A profile picture now shows even before its small preview is made.
- "Open media folder" button in the Photos panel shows where added photos are copied.

### Research and navigation tools
- Quick jump (Ctrl/Cmd+K, F4): find any person or command by typing.
- F-key shortcuts (F1 to F12) with Mac alternatives, and Help > Keyboard shortcuts.
- Research to-do panel on every person, tree-wide to-do list, GEDCOM `_TODO` import and export.
- Places explorer: every place with who was there; groups places spelled more than one way; change a spelling everywhere.
- Face tagging in photos; tagged photos appear on the tagged person's page and in the Gallery; face-crop profile pictures.
- History of changes (F12) with plain-English descriptions; click to step back; undo history is stored compressed
  (about a tenth of the memory) and holds 60 steps.
- Saved versions browser: compare a daily copy with today and bring back one person or the whole tree.
- Recent people and bookmarks.
- "Things to check" bar on the Individual page from the data checker, plus a "no sources yet" reminder.

### Charts and views
- Charts tab: fan chart (half, 240 degrees or full circle, 3 to 8 generations, click a gap to add a parent), hourglass,
  and lifespans; all printable.
- People tab: sortable, filterable table of everyone; save as CSV.
- View menu: text size, name style, date style, chart box contents, full screen (also in File and F11).
- Ready-made and saved panel layouts on the Individual page.
- "Show which parents" on every chart box (switch between birth and adoptive parents).
- About window centred; created by DGMCINT

### PDFs and profile photos
- Built-in PDF viewer (pure Rust, offline): pages, zoom, fit width; falls back to your PDF app for password-protected files.
- Add photos or documents now offers a filter for photos, PDFs, documents and recordings.
- Crop the profile photo to any part of a picture; photos are trimmed to fit, never stretched.
- View > Profile photo size (Small to Extra large).

### Notices
- Not-affiliated notice in About, README and the user guide.
- THIRD_PARTY_LICENSES.txt generated from Cargo.lock and shown in Help > Open-source licences.
- About moved to the top of the Help menu; credit shown as DGMCINT.

### Map, Memories and printing
- Map tab: offline world map with pins for births, marriages, deaths, burials and other events; this person, ancestors,
  descendants or everyone; year slider with Play; click a pin to list who was there; set positions for places not found.
  Built-in data: Natural Earth (public domain) and GeoNames town names (CC BY 4.0).
- Memories tab: stories (write and read), recordings, documents and PDFs, and notes, with filters and + Add.
  Gallery stays photos only and also has + Add.
- Printing redesigned: fits the page (long web addresses wrap), Letter size, page numbers and date in the footer,
  tidy dates; new family group sheet layout with parents, spouses, sex and numbered sources; pedigree with birth
  and death lines.
- View > Colours with 24 accent colours and 8 dark backgrounds as large swatches.
- The window opens larger (most of the screen, centred) and remembers its size.
- "Keep living people private" moved to the Reports menu.

### Security review
- Checked dependencies with cargo-audit and the code with clippy; fuzz-tested the GEDCOM reader with 3,000 damaged files.
- A GEDCOM file can only bring in photos, documents and recordings, never other files it names.
- Files open on Windows without going through the command shell.
- Print pages are written to the program's own folder, not the shared temporary folder.
- Spreadsheet (CSV) export cannot carry formulas.
- Story files are always kept inside the media folder.

### Archive, research and practice
- Welcome screen: import (with step-by-step PAF help), create new, open an archive, or explore the sample family.
- Practice mode with a made-up six-generation sample family (photos, tagged wedding photo, PDFs, story, sources,
  journal, confidence ratings); nothing is saved and the real tree is untouched.
- Family Tree Archive: one zip with the tree, all media, a GEDCOM copy and a readme; checked before it is used.
- Backup settings: hourly, daily or weekly; how many to keep; a second-copy folder that receives an archive.
- Confidence on every fact (Confirmed, Supported, Probable, Uncertain, Disputed), exported as `_CONF`.
- Research journal, on its own and per person.
- Historical events beside each timeline (world and regional), plus your own.
- Family statistics; surnames and where they are found; surname filter on the Map.
- Duplicate finder: sound-alike surnames, maiden names, nicknames, one-letter typos.
- Separate family trees (File > Family trees).
- Report designer with saved designs, print/PDF and CSV.
- Privacy and "Moving from PAF" sections in the README.
- Security: zip library on version 9 (fixes published advisories); archives are only read file by file into the
  media folder, never unpacked blindly.

### Tombstone calculator
- Tools > Tombstone calculator: a birth date from the death date and the age on a gravestone (years, months and days,
  years only, or "in his 73rd year"); exact dates or a one-year / one-month window; warnings for old-calendar dates,
  approximate dates and burial dates.
- Saves the answer as an estimated birth with a note and the gravestone as its source, and keeps the age with the death.
- Also on the Individual page ("Calculate birth from gravestone age...") and in Quick jump.

### Blank forms
- Reports > Forms: blank family group sheet, blank 4- and 5-generation pedigree charts with chart numbers for linking,
  and blank census worksheets for every United States census from 1790 to 1950 (columns numbered as on the original
  schedules, split over several sheets where the original was very wide).
- Canadian census worksheets for 1851 (1852) to 1931, including the 1906 and 1916 Prairie censuses, with
  province, district and sub-district boxes.
- United Kingdom census worksheets for England and Wales, 1841 to 1921, with notes on the extra Scottish questions.

### DNA, maps and layout
- New DNA tab: ethnicity estimates (table, bar chart and map; paste from the testing site), DNA matches (shared cM,
  segments, longest segment, prediction, side, notes, link to the tree), CSV import of match lists, a "matches by
  closeness" chart and a "How related?" guide from shared cM.
- New flat map look with a Map style choice: Match the app (built from the chosen background and accent colours),
  Charcoal, Warm grey, Slate blue or Paper. Used by the Map tab and the DNA map.
- Gallery and Memories are laid out as a grid that fits the window instead of running off the right edge.
- Y-DNA and mtDNA tests: haplogroup, test level, Y-STR markers (typed, pasted or from a file) or mtDNA mutations,
  matches with genetic distance and earliest known ancestor, and the father's or mother's line through the tree
  drawn as a path on the map.
- DNA imports read CSV, tab-separated, UTF-16 and Excel (.xlsx) files; 23andMe segment files are added up per
  person; raw DNA files are recognised and turned away; "Where do I get the file?" help for each company.
- The map wraps around at the date line.
- Blank family group sheet and pedigree charts with LDS ordinances; UK 1891 census form numbered as the original;
  piece, folio and page boxes on UK forms.
- Blank family group sheets and pedigree charts (plain and LDS) each print on one page, filling the paper
  edge to edge. The LDS family group sheet holds eight children and puts the couple's ordinances side by side.
- Removed the shrink-to-fit print script: it misjudged the page while printing and shrank or shifted pages
  that already fitted. Every printout is laid out to the paper width instead.
- Safari: printouts are sized in inches so they fit at Safari's 100% scale, family group sheets leave room for
  Safari's own header and footer, and a tip on the page (not printed) explains the Scale and Landscape settings.
- Vital facts on the Individual page no longer wrap one word per line.

### PAF files
- PAF 5 `.paf` files open directly through Import: names, sex, birth, death and marriage dates and places (exact
  dates and typed date phrases), husbands, wives, children in PAF's order, second marriages, and PAF's kept extra
  GEDCOM lines. Worked out clean-room from a user's own .paf and its GEDCOM export, and checked against all 2,306
  people and 733 families in that file.
- Details not decoded yet (christenings, burials, ordinances, notes, sources, non-birth child links, unusual date
  forms) are counted in the import report, never guessed.

### Portable versions
- Portable downloads for Windows, Mac (both chips) and Linux: the program plus a FamilyTreeData folder, ready for a USB drive.
- Make portable now carries every tree along; the Mac warns when macOS runs the app from a hidden temporary copy.

### Support
- Optional donation link in Help > About, the README and the GitHub Sponsor button.

### Known gaps
- `.paf` import reads the core facts only; export a GEDCOM from PAF for notes, sources, ordinances and other events.
- GEDCOM 7.0 is untested.
