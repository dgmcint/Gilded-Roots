# The photo book page

The photo book (Reports > Photo book) is one web page. Gilded Roots carries a packed copy of it in
`assets/photobook/photobook.html.z`; `src/photobook.rs` puts the family in and opens it in the browser.

To change it: edit the files here, then `npm install` (once, for the typefaces) and `python3 build.py`.
That writes `index.html`, which opens on its own with a sample family, and the packed copy for the program.

| File | What it holds |
| --- | --- |
| `shell.html` | The editor around the book: controls, page library, stickers, saving and printing |
| `book.js` | The book itself: every page template, the covers, and the GEDCOM reader |
| `world.js` | The extra period, world and family-roots styles, and the stickers. Add an entry to `S` for a new style |
| `art.js`, `map.js`, `sample.js` | Drawn ornaments, the map, the sample family |
| `book.css`, `world.css`, `covers.css` | How each style looks; `covers.css` is the materials and the printing rules |
| `img/` | Painted and rendered pictures. All were made for this book by the scripts below |
| `illum.py`, `ill_out.py` | The illuminated manuscript border |
| `folk.py`, `heritage.py`, `grounds.py` | The folk painting styles (German, Norwegian, Swedish, Danish, French, Italian, Russian) |
| `engrave.py`, `paint.py`, `cloth.py`, `tex.py`, `tiles.py`, `art.py` | The engraved portal, painted bands, woven cloth, tiles, leathers |
| `blender/` | 3D brass fittings, keepsakes, leather and the three modeled covers (needs the `bpy` package) |

The page must never load anything from the internet, and people in the tree must only reach it through
`book_data` in `src/photobook.rs`, which respects the privacy settings. Tests there check both.
