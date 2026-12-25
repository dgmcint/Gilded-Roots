//! Tools > Fill in missing sex: everyone with no sex entered, with a suggestion and the reason
//! for it, to look over and fill in together. The clues are their place in a marriage, how the
//! same first name is used elsewhere in the tree, a list of common names, and words such as Mrs.

use super::*;
use crate::i18n::tr;
use crate::website::trf;

/// First names that are nearly always a man's, in the languages the program is used in. Names
/// used for both (Marion, Leslie, Jean, Jan, Robin...) are left out on purpose.
const MEN: &str = "aaron abel abner abraham abram abrum absalom achille adalbert adam adelbert adolf adolph adolphus adrian agustin aksel alan alanson albert albertus albin albrecht alejandro aleksandr aleksander alessandro alexander alexandre alexei alfons alfonso alfred algernon allan allen aloysius alonzo aloys alphonse alphonso alvah alvaro alvin amasa ambrose ammon amos ananias anatoly anders andreas andres andrei andrew andrzej angelo angus anselm anson anthony antoine anton antoni antonin antonio antti archibald ari arie armand armando arne arnold aron arthur arturo arvid arvo asa asael asahel ashbel aubin august auguste augustin augustine augustus austin axel azariah baldwin balthasar barnabas barnaby barney barry bartholomew bartholomeus bartolomeo basil bastian ben benedict benedikt beniamino benito benjamin bennett benoit bernard bernardo bernd bernhard bernt bert berthold bertram bill birger bjarne bjorn blaine blake bogdan boleslaw boris brad bradford bradley brandon brendan brent brett brian brigham bruce bruno bryan bryant burton byron cade caesar caleb callum calvin carl carlo carlos carlton carsten caspar casper cecil cedric cesar chad charles charley charlie chester chris christen christiaan christian christoffer christoph christophe christopher clarence clark claude claudio claus clay clayton clement clemens cliff clifford clifton clinton clyde colin conrad constantine cornelis cornelius cory craig creston curt curtis cuthbert cyril cyrus dalton damian daniel daniele danny dante darius darrell darren darryl dave david dean delbert dennis derek derreck derrick dick diego dieter dietrich dirk dmitri dmitry dominic dominick donald dougald douglas duane dudley duncan dustin dwayne dwight dylan earl earnest ebenezer eberhard eddie edgar edmond edmund edouard eduard eduardo edvard edward edwin egbert egon eilif einar eino elbert eldon eleazer eli elias elihu elijah eliphalet elisha elkanah ellsworth elmer elton elvin elwood emanuel emery emil emile emilio enoch enos enrico enrique ephraim erasmus eric erich erick erik ernest ernesto ernst erwin esaias ethan etienne eugen eugene eugenio eustace evan everett ewald ezekiel ezra fabian federico felix ferdinand fernando filip filippo finlay finn fletcher florian floyd foster francesco francis francisco franciscus franco francois frank frans frantisek franz franklin fred frederic frederick frederik fredrick fredrik friedrich fritz fyodor gabor gabriel garret garrett garth gary gaspard gaston gavin geert gene geoffrey georg george georges georgy gerald gerard gerardus gerhard gerhardus gerrit gershom gideon gilbert giles giorgio giovanni giulio giuseppe glen glenn godfrey gordon gottfried gottlieb graham grant greg gregor gregorio gregory grover guglielmo guido guillaume guillermo gunnar gunther gus gustaf gustav gustave gustavus guy gyorgy gyula hakon halvor hans harald harlan harold harrison harry hartmann harvey hector heber heikki heinrich heinz helmut helmuth hendrick hendrik henk henning henri henrik henry herbert heribert herman hermann hermanus hezekiah hideo hilbert hiram hjalmar holger homer horace horst horatio howard hubert hugh hugo humphrey hyrum ian ichabod ignatius ignaz igor ilmari ilya immanuel increase ingvar ira irving irwin isaac isaak isaiah isidor isidore israel istvan ivan ivar iver jaakko jabez jack jackson jacob jacobus jacques jaime jake jakob jakub james janos jared jaroslav jarvis jason jasper javier jay jeff jefferson jeffery jeffrey jens jeremiah jeremias jeremy jerome jerry jesper jesse jesus jethro jim jimmie jimmy jiri joachim joannes joannis job joe joel johan johann johannes john johnny johny jon jonas jonathan jorge jorgen joris jose josef joseph josephus joshua josiah josias jozef juan juhan juhani juho jukka julian julien jules julio julius jurgen justin justus kaarle karel karl karol kasper kaspar keith ken kenneth kevin kjell klaus knud knut konrad konstantin kristian kristoffer kurt kustaa kyle lajos lambert lancelot lars laszlo laurent laurentius laurits lauritz lawrence lazarus leander leif lemuel leo leon leonard leonardo leonhard leonid leopold leroy lester levi lewis liam lincoln linus lionel llewellyn lloyd lorenz lorenzo lot lothar louis lowell lucas ludvig ludwig luigi luis luke luther lyle lyman lynwood magnus malachi malcolm manfred manuel marc marcel marcello marco marcus marcin marinus mario mark markus marshall martin martinus marvin mathew mathias mathieu mats matteo matthaus matthew matthias matti maurice max maxim maximilian maxwell melchior melvin merrill michael michal michel michele miguel mihail mikael mike mikhail mikko miklos milan miles milton miroslav mitchell mogens montgomery morris mortimer morten moses murray myron nahum napoleon nathan nathaniel neal ned nehemiah neil nels nelson nicholas nicolaas nicolas nicolaus niccolo niels nikita nikolai nikolaus nikolay nils noah noel norman norton obadiah octavius odd ola olaf olav ole oleg oliver olof omar orion orlando orrin orson orville oscar oskar osmund oswald otis otto owen pablo paolo parley pascal patrick paul paulus paavo pavel pedro peder pehr pekka per percival percy perry peter petr petrus phil philander philemon philip philipp philippe phillip phineas pierre piero piet pieter pietro piotr porter poul preston quentin rafael ralph ramon randall randolph randy rasmus raul ray raymond reginald reijo reinhard reinhold rene reuben rex reynold ricardo riccardo richard rick ricky robert roberto rocco roderick rodney rodolfo rodrigo roger roland rolf roman ronald ronnie roscoe ross rowland roy rube rudolf rudolph rufus rune rupert russell rutger salvador salvatore sampson samson samuel sanford santiago sean sebastian sergei sergey seth seymour shadrach shane shawn sherman sherwood siegfried sigmund sigurd silas silvester simeon simon solomon sophus soren spencer squire stanislaw stanislav stanley stefan stefano steffen stein stephan stephen sterling steve steven stewart stig stuart sven svend sverre sylvanus sylvester tadeusz taneli ted tennis terence thaddeus theobald theodor theodore theodoor theophilus thomas thor thorvald thurman tim timothy titus tobias toivo tomas tomasz tommaso tommy tor torsten travis trevor troy trygve ture tyler ulrich ulysses umberto uriah urban urho uwe vaclav valdemar valentin valentine vasily vaino vern vernon verner victor viktor vilhelm vilmos vincent vincente vincenzo virgil vito vladimir vladislav volker waldemar waldo wallace walter walther warren wayne wendell werner wesley wilbur wilford wilfred wilhelm wilhelmus wilho wilkie willard willem willi william willis wilson winfield winfred winston wladyslaw wojciech wolfgang woodrow xavier yngve yrjo yuri yves zachariah zacharias zachary zadock zebulon zoltan";

/// The same for women.
const WOMEN: &str = "aase abbie abby abigail achsah ada adah adela adelaide adele adelheid adelia adelina adeline adriana agatha agda aggie agnes agnese agneta agnieszka aida aila aili aileen aino alberta alena alexandra alexandrina alexis alfreda alice alicia aliena alina aline alison allison alma almira alta althea alvina alyssa amalia amalie amanda amber amelia amelie amey amparo amy ana anastasia angela angelica angelina angeline angelique anita ann anna annabel annabelle anne anneke anneli anneliese annelise annemarie annetta annette annie annika annis annmarie antje antoinette antonia antonie april arabella ariana arleen arlene arline asta astrid athalia audrey augusta aune aurelia aurora ava barbara barbel barbro bathsheba beata beate beatrice beatrix beatriz becky belinda belle benedicta benedicte benigna berit bernadette bernadine bernice bertha berta bessie beth bethany bethia betsey betsy bette bettina betty beulah bianca birgit birgitta birgitte birte blanche blanka bodil bonnie bozena brenda bridget brigid brigitta brigitte brita britt britta brittany brunhilde caitlin calista camilla candace candice cara carina carla carlotta carmela carmen carol carole carolina caroline carolyn carrie caterina catharina catharine catherina catherine cathleen cathrine cathy cecelia cecile cecilia cecilie celeste celestine celia celina charity charlene charlotta charlotte chastity chiara chloe christa christiana christiane christina christine christy cindy claire clara clare clarice clarinda clarissa claudette claudia clementina clementine cleo clotilde colette colleen concepcion constance consuelo cora cordelia corinne cornelia cristina crystal cynthia cyntha dagmar dagny daisy danielle daniela daphne darlene dawn deanna debbie deborah debra deidre delia delilah della delores delphine denise dessie diana diane dianna dianne dina dinah dolores domenica donna dora dorcas doreen dorete doris dorit dorotea dorothea dorothee dorothy dorte drusilla ebba eda edie edith edna edwina effie eila eileen eira ekaterina elaine elda eleanor eleanora elena eleonora eleonore elfrieda elina elinor elisa elisabet elisabeth elisabetta elise eliza elizabeth elizaveta ella elke ellen ellinor elma elmira elna eloise elsa elsbeth else elsie elspet elspeth elva elvira emelia emeline emerentia emilia emilie emily emma emmy enid erika erma erna ernestine esmeralda essie estella estelle esther ethel etta eudora eugenia eugenie eula eulalia eunice euphemia eva evangeline eve eveline evelyn evelina ewa experience faith fannie fanny fay faye felicia felicity fern fernanda filomena fiona flora florence florentina florrie frances francesca francine francisca franciska francoise franziska freda frederica frederikke freya frida frieda gabriela gabriella gabrielle galina gemma genevieve georgette georgia georgiana georgina geraldine gerda germaine gerta gertie gertrud gertrude gertruida ginger gina giovanna gisela gitte giulia giuseppina gladys gloria golda goldie grace gracie grazyna greta gretchen grete gretel griet grietje griselda gro gudrun guadalupe gunhild gunilla gunvor gussie gwen gwendolen gwendolyn halina hanna hannah hanne hannelore harriet harriett harriette hattie hazel heather hedda hedvig hedwig heidi heleen helen helena helene helga helle helmi helvi henrietta henriette henrika hepzibah hephzibah hermina hermine hertha hester hettie hilary hilda hildegard hildred hilja hilma hollie holly honora hope hortense hulda ida ilona ilse imogene ina ines ingeborg ingeburg inger ingrid inka iola iona irena irene irina iris irma irmgard isabel isabella isabelle isobel iva ivana ivonne jacqueline jadwiga jana jane janet janice janina janneke janette jantje jarmila jeanette jeanne jeannette jeannie jemima jennet jennie jennifer jenny jerusha jessica jill jitka jo joan joann joanna joanne jocelyn johanna johanne jolanda jonna josefa josefina josefine josephine joy joyce juana juanita judith judy julia juliana juliane julianna julianne julie juliet juliette june jutta kaarina kaisa karen karin karla karolina karoline katarina katarzyna kate katerina katharina katharine katherine kathleen kathryn kathy katie katrina katrine katy kay keren kerstin keturah keziah kirsi kirsten kirsti kirstine kitty klara kristen kristiane kristin kristina kristine laila lana laura lauren laurina laurine lavina lavinia lea leah leila lela lelia lempi lena lenore leona leonie leonor leonora leota leticia letitia letty libby lida liesel lila lilian lilla lillian lillie lilly lily lina linda linnea lisa lisbeth lise lisette liv livia liz liza lizzie lois lola lora lorena loretta lorna lorraine lotta lotte lottie louella louisa louise lovina luann lucia lucie lucienne lucille lucinda lucretia lucy ludmila luella luisa luise lula lulu luna lutie lydia lyda lyubov mabel mable maddalena madeleine madeline madge mae magda magdalena magdalene maggie magnhild mahala maija maire malin malinda malgorzata malvina mamie mandy marcella marcia margaret margareta margarete margaretha margarethe margaretta margarita marge margery margherita margie margit margot margret margrethe marguerite margrieta maria mariah mariam marian mariana marianna marianne marie marieke mariella marietta marika marilyn marina marit marita marja marjatta marjorie marjory marla marlene marta martha marthe martina mary maryann marya mathilda mathilde matilda matilde mattie maud maude maureen mavis maxine may medea mehitable meghan melanie melba melinda melissa mercedes mercy meredith merete mette mia michaela michelle mildred millicent millie mimi mina minerva minna minnie mindy miranda miriam mirjam moira mollie molly mona monica monika monique muriel myra myriam myrna myrtle mya nadezhda nadia nadine nancy nanette nannie naomi natalia natalie natasha nell nellie nelly neoma nettie neva nicole nicoletta nina nora noreen norma novella octavia odette olena olga olive olivia ollina oma opal ophelia orpha ottilia ottilie paige pamela pansy parthenia patience patricia patsy patty paula paulina pauline pearl pearle peggy penelope perpetua petra petronella phebe philippa philomena phoebe phyllis piroska polly portia priscilla prudence rachael rachel rachell ragna ragnhild raili ramona raquel rauha rebecca rebecka rebekah regina regine rena renata renee rhoda rhodie rhonda rikke rita riitta roberta romana ronja rosa rosalie rosalind rosamond rosanna rose roseanne rosella roselyn rosemarie rosemary rosetta rosie rosina roxana roxanna rowena roza ruby ruth ruthie sabina sabine sabrina sadie saima sally salome samantha sandra sanna sara sarah sari savannah selena selina selma senja serena sharon sheila shelby sherry shirley sibyl sidsel sierra sigrid signe silvia simona sina siri sisko sissel sofia sofie solveig sondra sonia sonja sophia sophie sophronia stacey stella stephanie stina submit sue sunniva susan susana susanna susannah susanne susie suzanna suzanne svetlana swantje sybil sybilla sylvia sylvie synnove synnove tabitha tamara tammy tanya tatiana tatyana temperance teresa terese terhi thankful thea theda thelma theodora theodosia theresa therese theresia thirza thora thursa thyra tia tiffany tillie tina tirza tryphena tryphosa tove trina trine trudy trijntje tuulikki tyra ulla ulrica ulrika ulrike una ursula valborg valentina valeria valerie vanessa vashti velma vendla vera verna verona veronica veronika veronique vesta vibeke vicki vicky victoria viktoria vilhelmina vilma viola violet violetta virginia virginie viviana wanda wendy wenche whitney wilhelmina wilhelmine willa wilma winifred winnie xenia ylva yolanda yvette yvonne zelda zella zelma zilpah zina zita zoe zofia zsofia zuzana";

/// Short forms as clerks wrote them.
const SHORT: &[(&str, &str)] = &[
    ("wm", "M"), ("geo", "M"), ("chas", "M"), ("thos", "M"), ("jas", "M"), ("jno", "M"), ("robt", "M"), ("saml", "M"), ("danl", "M"), ("benj", "M"), ("alexr", "M"), ("alex", "M"), ("jos", "M"), ("edw", "M"), ("edwd", "M"),
    ("richd", "M"), ("fredk", "M"), ("nathl", "M"), ("abm", "M"), ("theo", "M"), ("margt", "F"), ("eliz", "F"), ("eliza", "F"), ("cath", "F"), ("kath", "F"), ("elizth", "F"),
];

/// Letters without their accents, small, so that "Søren" and "Soren" are one name.
fn plain(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ą' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'ě' | 'ę' | 'ē' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'ī' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ő' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'ů' | 'ű' => 'u',
            'ý' => 'y',
            'ç' | 'č' | 'ć' => 'c',
            'š' | 'ś' => 's',
            'ž' | 'ź' | 'ż' => 'z',
            'ñ' | 'ń' | 'ň' => 'n',
            'ř' => 'r',
            'ł' => 'l',
            _ => c,
        })
        .collect()
}

/// The first real name among the given names: not an initial, a title or a nickname in brackets.
fn first_name(given: &str) -> Option<&str> {
    let given = given.split(['(', '"', '\u{201c}']).next().unwrap_or("");
    given.split(|c: char| c.is_whitespace() || c == '-' || c == '.' || c == ',').find(|w| {
        let p = plain(w);
        p.chars().count() > 1 && !matches!(p.as_str(), "dr" | "rev" | "lt" | "capt" | "col" | "gen" | "sgt" | "maj" | "mr" | "mrs" | "miss" | "ms" | "sir" | "lady" | "unknown" | "living" | "infant" | "baby" | "child" | "son" | "daughter" | "unnamed" | "stillborn")
    })
}

/// How sure a suggestion is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Sure {
    Yes,
    /// The clues disagree.
    Mixed,
    /// Nothing to go on.
    No,
}

pub(crate) struct Row {
    pub(crate) id: u32,
    label: String,
    /// "M", "F" or not chosen.
    pub(crate) sex: &'static str,
    pub(crate) sure: Sure,
    why: String,
    /// To be filled in.
    pub(crate) on: bool,
    /// Chosen by hand: kept when the list is made again.
    mine: bool,
}

pub(crate) struct SexFill {
    rows: Vec<Row>,
    /// Which list is showing: suggestions, mixed, no clue.
    show: Sure,
    find: String,
    ver: u64,
}

/// Everyone with no sex entered, with what the tree suggests.
pub(crate) fn suggest(db: &Db) -> Vec<Row> {
    let men: HashSet<&str> = MEN.split(' ').collect();
    let women: HashSet<&str> = WOMEN.split(' ').collect();
    // how each first name is used where the sex is known
    let mut known: HashMap<String, (u32, u32)> = HashMap::new();
    for p in db.people.values() {
        if let Some(n) = first_name(&p.given) {
            let e = known.entry(plain(n)).or_default();
            match p.sex.as_str() {
                "M" => e.0 += 1,
                "F" => e.1 += 1,
                _ => {}
            }
        }
    }
    // the places people have in their marriages: (as husband, as wife), and a partner
    let mut place: HashMap<u32, (u32, u32, Option<u32>)> = HashMap::new();
    for f in db.fams.values() {
        for (who, other, wife) in [(f.h, f.w, false), (f.w, f.h, true)] {
            let Some(i) = who else { continue };
            let e = place.entry(i).or_default();
            if wife { e.1 += 1 } else { e.0 += 1 }
            e.2 = e.2.or(other);
        }
    }
    let mut out = Vec::new();
    for (id, p) in &db.people {
        if p.sex == "M" || p.sex == "F" {
            continue;
        }
        let mut clues: Vec<(&'static str, String)> = Vec::new();
        if let Some((h, w, other)) = place.get(id) {
            let with = other.and_then(|o| db.people.get(&o)).map(styled_name).filter(|n| !n.trim().is_empty());
            if *w == 0 {
                clues.push(("M", with.map_or_else(|| tr("Entered as the father").to_string(), |n| trf("Entered as husband of {}", &[&n]))));
            } else if *h == 0 {
                clues.push(("F", with.map_or_else(|| tr("Entered as the mother").to_string(), |n| trf("Entered as wife of {}", &[&n]))));
            }
        }
        if let Some(n) = first_name(&p.given) {
            let k = plain(n);
            let (m, f) = known.get(&k).copied().unwrap_or_default();
            if m >= 2 && m >= f * 19 {
                clues.push(("M", trf("{} in your tree named {} are male", &[&m.to_string(), n])));
            } else if f >= 2 && f >= m * 19 {
                clues.push(("F", trf("{} in your tree named {} are female", &[&f.to_string(), n])));
            } else if m > 0 && f > 0 {
                // used for both here, whatever the list says
            } else if let Some(s) = SHORT.iter().find(|x| x.0 == k).map(|x| x.1).or(if men.contains(k.as_str()) { Some("M") } else if women.contains(k.as_str()) { Some("F") } else { None }) {
                clues.push((s, if s == "M" { trf("{} is a man's name", &[n]) } else { trf("{} is a woman's name", &[n]) }));
            }
        }
        let title = plain(&p.prefix);
        let words: Vec<String> = p.name.split_whitespace().map(plain).collect();
        let has = |w: &str| title == w || words.iter().any(|x| x == w);
        if ["mrs", "miss", "lady", "frau"].iter().any(|w| has(w)) || !p.maiden.trim().is_empty() {
            clues.push(("F", tr("A woman's title or a maiden name").to_string()));
        } else if ["mr", "sir", "herr", "jr", "sr"].iter().any(|w| has(w)) || matches!(plain(&p.suffix).as_str(), "jr" | "sr" | "ii" | "iii" | "iv" | "esq") {
            clues.push(("M", tr("Mr, Jr or Sr in the name").to_string()));
        }
        let sn = plain(&p.surname);
        if ["dotter", "datter", "dottir"].iter().any(|e| sn.ends_with(e)) {
            clues.push(("F", trf("{} means daughter of", &[p.surname.trim()])));
        }
        let men = clues.iter().filter(|c| c.0 == "M").count();
        let sure = if clues.is_empty() { Sure::No } else if men == 0 || men == clues.len() { Sure::Yes } else { Sure::Mixed };
        let sex = if sure == Sure::Yes { clues[0].0 } else { "" };
        out.push(Row { id: *id, label: db.label(*id), sex, sure, why: clues.into_iter().map(|c| c.1).collect::<Vec<_>>().join(" \u{00b7} "), on: sure == Sure::Yes, mine: false });
    }
    // people with no name at all come last
    out.sort_by_cached_key(|r| (r.sure, db.people[&r.id].name.trim().is_empty(), db.people[&r.id].surname.to_lowercase(), db.people[&r.id].given.to_lowercase(), r.id));
    out
}

impl App {
    /// Tools > Fill in missing sex.
    pub(crate) fn open_sexfill(&mut self) {
        let rows = suggest(&self.db);
        let show = rows.first().map_or(Sure::Yes, |r| r.sure);
        self.x.sexfill = crate::winframe::some("sexfill", SexFill { rows, show, find: String::new(), ver: self.x.data_ver });
    }

    /// Fill in the ticked ones. Returns how many.
    pub(crate) fn sexfill_apply(&mut self) -> usize {
        let Some(s) = &self.x.sexfill else { return 0 };
        let set: Vec<(u32, &'static str)> = s.rows.iter().filter(|r| r.on && !r.sex.is_empty()).map(|r| (r.id, r.sex)).collect();
        let mut n = 0;
        for (id, sex) in set {
            // (someone may have been changed or removed since the list was made)
            if let Some(p) = self.db.people.get_mut(&id).filter(|p| p.sex != "M" && p.sex != "F") {
                p.sex = sex.into();
                p.fvals.remove("SEX");
                n += 1;
            }
        }
        if n > 0 {
            self.x.next_label = Some(format!("Filled in the sex of {n} people"));
            self.dirty = true;
            self.status = trf("Filled in the sex of {} people. Undo takes it back.", &[&n.to_string()]);
        }
        n
    }

    pub(crate) fn sexfill_window(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        // read again when the tree has changed, keeping what was chosen
        if self.x.sexfill.as_ref().is_some_and(|s| s.ver != self.x.data_ver) {
            let mut rows = suggest(&self.db);
            if let Some(s) = &mut self.x.sexfill {
                let was: HashMap<u32, (&'static str, bool)> = s.rows.iter().filter(|r| r.mine).map(|r| (r.id, (r.sex, r.on))).collect();
                for r in &mut rows {
                    if let Some((sex, on)) = was.get(&r.id) {
                        (r.sex, r.on, r.mine) = (sex, *on, true);
                    }
                }
                s.rows = rows;
                s.ver = self.x.data_ver;
            }
        }
        let Some(s) = &mut self.x.sexfill else { return };
        let (mut open, mut apply) = (true, false);
        crate::look::window_of("sexfill", crate::look::wtitle(tr("Fill in missing sex"))).open(&mut open).default_size([720.0, 560.0]).min_width(560.0).show(ctx, |ui| {
            if s.rows.is_empty() {
                ui.label(tr("Everyone in this tree has their sex entered."));
                return;
            }
            ui.label(trf("{} people have no sex entered. Look over the suggestions, untick any that are wrong, and fill in the rest together.", &[&s.rows.len().to_string()]));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let n = |k: Sure| s.rows.iter().filter(|r| r.sure == k).count().to_string();
                let tabs = [(Sure::Yes, trf("Suggested ({})", &[&n(Sure::Yes)])), (Sure::Mixed, trf("Clues disagree ({})", &[&n(Sure::Mixed)])), (Sure::No, trf("No clue ({})", &[&n(Sure::No)]))];
                for (k, name) in tabs {
                    ui.selectable_value(&mut s.show, k, name);
                }
                ui.add(egui::TextEdit::singleline(&mut s.find).hint_text(tr("Filter by name or reason")).desired_width(190.0));
            });
            ui.separator();
            let words: Vec<String> = s.find.to_lowercase().split_whitespace().map(String::from).collect();
            let shown: Vec<usize> = (0..s.rows.len()).filter(|i| s.rows[*i].sure == s.show && { let h = format!("{} {}", s.rows[*i].label, s.rows[*i].why).to_lowercase(); words.iter().all(|w| h.contains(w)) }).collect();
            let row_h = ui.spacing().interact_size.y.max(22.0);
            let foot = 58.0;
            let height = (ui.available_height() - foot).max(160.0);
            egui::ScrollArea::vertical().id_salt(("sexfill", s.show as u8)).auto_shrink([false, false]).max_height(height).show_rows(ui, row_h, shown.len(), |ui, range| {
                let w = ui.available_width();
                for i in range {
                    let r = &mut s.rows[shown[i]];
                    ui.horizontal(|ui| {
                        ui.set_height(row_h);
                        r.mine |= ui.add_enabled(!r.sex.is_empty(), egui::Checkbox::without_text(&mut r.on)).on_hover_text(tr("Fill in this one")).changed();
                        for (sex, name) in [("M", tr("Male")), ("F", tr("Female"))] {
                            if ui.selectable_label(r.sex == sex, name).clicked() {
                                // a click on the one chosen takes it away again
                                (r.sex, r.on) = if r.sex == sex { ("", false) } else { (sex, true) };
                                r.mine = true;
                            }
                        }
                        let name_w = (w * 0.4).max(200.0);
                        ui.allocate_ui_with_layout(vec2(name_w, row_h), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(name_w);
                            if ui.add(egui::Label::new(RichText::new(&r.label).color(ui.visuals().hyperlink_color)).truncate().sense(Sense::click())).on_hover_text(tr("Go to this person")).clicked() {
                                *act = Some(Action::Open(r.id));
                            }
                        });
                        ui.add(egui::Label::new(RichText::new(&r.why).small().weak()).truncate());
                    });
                }
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let n = s.rows.iter().filter(|r| r.on && !r.sex.is_empty()).count();
                if ui.add_enabled(n > 0, egui::Button::new(RichText::new(trf("Fill in {} people", &[&n.to_string()])).strong())).clicked() {
                    apply = true;
                }
                ui.separator();
                if ui.button(tr("Tick all shown")).clicked() {
                    shown.iter().for_each(|i| (s.rows[*i].on, s.rows[*i].mine) = (!s.rows[*i].sex.is_empty(), true));
                }
                if ui.button(tr("Untick all shown")).clicked() {
                    shown.iter().for_each(|i| (s.rows[*i].on, s.rows[*i].mine) = (false, true));
                }
                ui.label(RichText::new(tr("Undo takes it all back.")).small().weak());
            });
        });
        if apply {
            self.sexfill_apply();
            // names just filled in are clues for others, so look again
            let rows = suggest(&self.db);
            if let Some(s) = &mut self.x.sexfill {
                s.show = rows.first().map_or(Sure::Yes, |r| r.sure);
                (s.rows, s.ver) = (rows, self.x.data_ver);
            }
        }
        if !open {
            self.x.sexfill = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who(name: &str, sex: &str) -> Person {
        let (given, surname) = name.rsplit_once(' ').unwrap();
        Person { name: name.into(), given: given.into(), surname: surname.into(), sex: sex.into(), ..Default::default() }
    }

    #[test]
    fn the_name_lists_do_not_overlap() {
        let men: HashSet<&str> = MEN.split(' ').collect();
        let both: Vec<&str> = WOMEN.split(' ').filter(|w| men.contains(w)).collect();
        assert!(both.is_empty(), "{both:?}");
        assert!(MEN.split(' ').chain(WOMEN.split(' ')).all(|w| plain(w) == w), "written as they are looked up");
    }

    #[test]
    fn suggestions_come_from_marriages_and_names_and_are_undone_together() {
        let mut app = App::for_test(Db::default());
        let p = &mut app.db.people;
        p.insert(1, who("Orla Test", "F"));
        p.insert(2, who("Orla Other", "F"));
        p.insert(3, who("Orla Third", "")); // only the tree knows this name
        p.insert(4, who("J. William \"Bill\" Test", ""));
        p.insert(5, who("Zzyx Test", "")); // a wife
        p.insert(6, who("Mary Mixed", "")); // entered as a husband
        p.insert(7, who("Qqqq Nobody", ""));
        p.insert(8, who("Søren Dane", ""));
        app.db.fams.insert(1, Family { h: Some(4), w: Some(5), ..Default::default() });
        app.db.fams.insert(2, Family { h: Some(6), ..Default::default() });
        app.last_json = serde_json::to_string(&app.db).unwrap();
        app.remember_state();
        app.open_sexfill();
        let got: HashMap<u32, (&str, Sure)> = app.x.sexfill.as_ref().unwrap().rows.iter().map(|r| (r.id, (r.sex, r.sure))).collect();
        assert_eq!(got.len(), 6);
        assert_eq!(got[&3], ("F", Sure::Yes));
        assert_eq!(got[&4], ("M", Sure::Yes));
        assert_eq!(got[&5], ("F", Sure::Yes));
        assert_eq!(got[&6], ("", Sure::Mixed));
        assert_eq!(got[&7], ("", Sure::No));
        assert_eq!(got[&8], ("M", Sure::Yes));
        assert_eq!(app.sexfill_apply(), 4, "nobody the clues do not agree on");
        assert_eq!((app.db.people[&5].sex.as_str(), app.db.people[&6].sex.as_str()), ("F", ""));
        app.track();
        app.undo_action();
        assert!(app.db.people[&5].sex.is_empty() && app.db.people[&3].sex.is_empty());
    }

    /// How often the suggestions are right on a real tree, for those whose sex is known:
    /// SEX_JSON=<tree.json> cargo test --release sex_check -- --ignored --nocapture
    #[test]
    #[ignore]
    fn sex_check() {
        let db: Db = serde_json::from_str(&std::fs::read_to_string(std::env::var("SEX_JSON").unwrap()).unwrap()).unwrap();
        let rows = suggest(&db);
        let n = |s: Sure| rows.iter().filter(|r| r.sure == s).count();
        println!("no sex: {}; suggested {}, mixed {}, no clue {}", rows.len(), n(Sure::Yes), n(Sure::Mixed), n(Sure::No));
        rows.iter().filter(|r| r.sure == Sure::Mixed).take(40).for_each(|r| println!("  mixed {} | {}", r.label, r.why));
        println!("  no clue: {}", rows.iter().filter(|r| r.sure == Sure::No).map(|r| db.people[&r.id].given.clone()).collect::<Vec<_>>().join(", "));
        // hide a tenth of those known at a time, and see what is made of them
        let mut known: Vec<u32> = db.people.iter().filter(|(_, p)| p.sex == "M" || p.sex == "F").map(|(i, _)| *i).collect();
        known.sort();
        let (mut right, mut wrong, mut left) = (0, Vec::new(), 0);
        for part in 0..10 {
            let mut d = db.clone();
            let hide: Vec<u32> = known.iter().copied().skip(part).step_by(10).collect();
            hide.iter().for_each(|i| d.people.get_mut(i).unwrap().sex.clear());
            let rows: HashMap<u32, Row> = suggest(&d).into_iter().map(|r| (r.id, r)).collect();
            for i in hide {
                match &rows[&i] {
                    r if r.sure != Sure::Yes => left += 1,
                    r if r.sex == db.people[&i].sex => right += 1,
                    r => wrong.push(format!("{} is {}: {}", r.label, db.people[&i].sex, r.why)),
                }
            }
        }
        println!("known people: right {right}, wrong {}, left open {left}\n{}", wrong.len(), wrong.join("\n"));
    }
}
