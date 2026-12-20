//! The main branches of humanity's paternal (Y-DNA) and maternal (mtDNA) family trees, for the DNA
//! certificate: a plain title, a few words about where each branch arose and where it is found
//! today, and the broad route it is thought to have taken out of Africa. These are outlines from
//! widely published studies, not the journey of anyone's own ancestors, and the dates are rough.

/// Points on the routes, as (longitude, latitude).
mod at {
    pub const EA: (f32, f32) = (36.5, 4.0);
    pub const HORN: (f32, f32) = (43.5, 12.0);
    pub const SINAI: (f32, f32) = (33.5, 29.5);
    pub const LEVANT: (f32, f32) = (36.5, 33.5);
    pub const MESO: (f32, f32) = (44.0, 33.5);
    pub const ZAGROS: (f32, f32) = (47.0, 35.5);
    pub const CAUC: (f32, f32) = (44.5, 42.0);
    pub const IRAN: (f32, f32) = (54.0, 32.5);
    pub const ARAB: (f32, f32) = (46.0, 21.0);
    pub const CASIA: (f32, f32) = (64.0, 41.0);
    pub const SASIA: (f32, f32) = (78.0, 22.0);
    pub const TIBET: (f32, f32) = (88.0, 31.5);
    pub const SEA: (f32, f32) = (102.0, 15.0);
    pub const SUNDA: (f32, f32) = (112.0, -1.0);
    pub const GUINEA: (f32, f32) = (144.0, -6.0);
    pub const EASIA: (f32, f32) = (112.0, 32.0);
    pub const MONGOL: (f32, f32) = (104.0, 47.0);
    pub const ALTAI: (f32, f32) = (87.0, 50.0);
    pub const SIB: (f32, f32) = (105.0, 60.0);
    pub const FAREAST: (f32, f32) = (150.0, 64.0);
    pub const BERING: (f32, f32) = (-168.0, 65.5);
    pub const ALASKA: (f32, f32) = (-150.0, 63.0);
    pub const NAM: (f32, f32) = (-100.0, 42.0);
    pub const SAM: (f32, f32) = (-63.0, -12.0);
    pub const STEPPE: (f32, f32) = (42.0, 48.0);
    pub const URAL: (f32, f32) = (58.0, 57.0);
    pub const ANAT: (f32, f32) = (33.0, 39.0);
    pub const AEGEAN: (f32, f32) = (23.5, 38.5);
    pub const BALK: (f32, f32) = (21.0, 43.5);
    pub const CEUR: (f32, f32) = (13.0, 49.0);
    pub const ALPS: (f32, f32) = (9.0, 46.5);
    pub const NSEA: (f32, f32) = (8.0, 53.0);
    pub const WEUR: (f32, f32) = (2.0, 47.0);
    pub const IBER: (f32, f32) = (-4.0, 40.0);
    pub const BRIT: (f32, f32) = (-2.5, 53.5);
    pub const NWIRE: (f32, f32) = (-8.0, 54.6);
    pub const SCAN: (f32, f32) = (14.0, 61.0);
    pub const FINN: (f32, f32) = (26.0, 63.0);
    pub const EEUR: (f32, f32) = (30.0, 52.0);
    pub const NAFR: (f32, f32) = (3.0, 32.0);
    pub const EGYPT: (f32, f32) = (31.0, 27.0);
    pub const SAHEL: (f32, f32) = (15.0, 13.0);
    pub const WAFR: (f32, f32) = (-2.0, 10.0);
    pub const CAMEROON: (f32, f32) = (11.0, 5.0);
    pub const CAFR: (f32, f32) = (20.0, 1.0);
    pub const SAFR: (f32, f32) = (23.0, -25.0);
}
use at::*;

/// One branch of the tree.
#[derive(Debug, PartialEq)]
pub(crate) struct Haplo {
    /// The usual short name: "R1b", "I1", "H", "U5".
    pub key: &'static str,
    /// Other names it goes by: the defining SNPs ("M269") of the Y-DNA branches.
    pub snps: &'static [&'static str],
    /// A plain title, used after the haplogroup on the certificate.
    pub title: &'static str,
    pub about: &'static str,
    /// The route, from East Africa to where the branch is most at home today (the last point).
    pub route: &'static [(f32, f32)],
}


macro_rules! h {
    ($k:expr, [$($s:expr),*], $t:expr, $a:expr, [$($p:expr),*]) => {
        Haplo { key: $k, snps: &[$($s),*], title: $t, about: $a, route: &[$($p),*] }
    };
}

/// Y-DNA: the father's father's line.
pub(crate) const Y: &[Haplo] = &[
    h!("A", ["L1085", "M91", "P97"], "the oldest African lines",
        "Haplogroup A holds some of the oldest branches of the human paternal tree. It is found mostly in Africa, especially among the San and Khoe peoples of the south and in parts of East and Central Africa.",
        [EA, CAFR, SAFR]),
    h!("B", ["M60", "M181"], "the Central African line",
        "Haplogroup B is one of the oldest branches of the paternal tree. It is found mostly in Central Africa, among the Mbuti, Baka and other forest peoples, and in East Africa.",
        [EA, CAFR]),
    h!("C", ["M130", "M216", "M217", "M48", "M38"], "the coastal road to Asia",
        "Haplogroup C was among the first lines to leave Africa, more than 50,000 years ago, following the coasts of Arabia and India. It reached Australia early, and one branch became the most common line in Mongolia, Kazakhstan and parts of Siberia, and among some Native peoples of North America.",
        [EA, HORN, ARAB, SASIA, SEA, EASIA, MONGOL]),
    h!("D", ["M174", "CTS3946", "M55", "M15"], "the line of Tibet and Japan",
        "Haplogroup D left Africa more than 50,000 years ago. Today it is found mainly in Tibet, among the Ainu and other peoples of Japan, and in the Andaman Islands, far apart from one another: the remains of a once wider spread.",
        [EA, HORN, ARAB, SASIA, TIBET]),
    h!("E1b1a", ["M2", "V38", "U174", "U175", "M191", "L485"], "the West and Central African line",
        "Haplogroup E-M2 is the most common paternal line in West and Central Africa. It spread east and south across the continent with the Bantu-speaking farmers about 3,000 to 5,000 years ago, and it is common among African Americans and in the Caribbean.",
        [EA, SAHEL, CAMEROON, SAFR]),
    h!("E-V13", ["V13", "CTS1273"], "the Balkan line",
        "E-V13 is a branch of E-M35 that came into Europe from the Near East, probably with early farmers. It is most common today in the Balkans, in Albania, Kosovo, Greece and Bulgaria, and is found across southern and central Europe.",
        [EA, EGYPT, LEVANT, ANAT, BALK]),
    h!("E-M81", ["M81", "M183"], "the Berber line",
        "E-M81 is a branch of E-M35 that is the most common paternal line in North Africa, among the Berber (Amazigh) peoples of Morocco, Algeria and Tunisia. It is also found in Spain, Portugal and Sicily.",
        [EA, EGYPT, NAFR]),
    h!("E1b1b", ["M215", "M35", "V68", "M78", "V12", "V22", "V32", "Z827", "M123", "M34"], "the Northeast African and Mediterranean line",
        "Haplogroup E-M35 arose in Northeast Africa. Its branches spread up the Nile, across North Africa and into the Near East, and reached Europe with farmers and seafarers. It is common in Ethiopia, Somalia, Egypt, North Africa, the Near East and around the Mediterranean.",
        [EA, EGYPT, LEVANT]),
    h!("E", ["M96", "P147", "P177"], "the great African line",
        "Haplogroup E arose about 60,000 to 70,000 years ago, probably in East Africa. Its branches are now the most common paternal lines across most of Africa, and some spread into the Near East and around the Mediterranean.",
        [EA]),
    h!("F", ["M89", "M213", "P14"], "the root of most lines outside Africa",
        "Haplogroup F is the parent of most of the paternal lines found outside Africa today, from G, I and J to N, O, Q and R. Its men left Africa more than 50,000 years ago, and the branch itself is now rare, found mainly in South Asia.",
        [EA, HORN, ARAB, MESO]),
    h!("G", ["M201", "P287", "P15", "L497", "U1", "L223", "M406"], "the line of the first farmers",
        "Haplogroup G arose in the Near East or the Caucasus. Its men were among the farmers who brought crops and herds into Europe about 8,000 years ago. Today it is most common in the Caucasus, especially in Georgia and North Ossetia, and is found in Sardinia, the Alps, Iran and Turkey.",
        [EA, SINAI, LEVANT, ZAGROS, CAUC]),
    h!("H", ["M69", "L901", "M52"], "the South Asian line",
        "Haplogroup H is an old branch found mainly in India, Pakistan, Sri Lanka and Nepal, and among the Romani people who came from India to Europe about a thousand years ago.",
        [EA, HORN, ARAB, IRAN, SASIA]),
    h!("I1", ["M253", "M307", "P30", "DF29", "Z58", "Z63", "L22"], "the Scandinavian line",
        "Haplogroup I1 is a branch of I, Europe's oldest native line. Its men today share an ancestor who lived about 4,500 years ago, probably in Scandinavia. It is most common in Sweden, Norway, Denmark and Finland, and was carried around the North Sea by the Angles, Saxons and Vikings.",
        [EA, SINAI, LEVANT, ANAT, BALK, CEUR, SCAN]),
    h!("I2", ["M438", "P215", "L460", "P37", "M423", "M223", "CTS10228", "M26", "L161"], "the Balkan and Sardinian line",
        "Haplogroup I2 is a branch of I, Europe's oldest native line, carried by the hunters who lived there through the last Ice Age. It is most common today in the western Balkans, in Bosnia, Croatia and Serbia, and in Sardinia, and is found across eastern and northern Europe.",
        [EA, SINAI, LEVANT, ANAT, BALK]),
    h!("I", ["M170", "P19", "M258", "U179"], "Europe's oldest line",
        "Haplogroup I arose more than 40,000 years ago and is the paternal line most closely tied to Europe's first hunters, who lived there through the last Ice Age. Its two main branches, I1 and I2, are found today in Scandinavia and the Balkans.",
        [EA, SINAI, LEVANT, ANAT, BALK, CEUR]),
    h!("J1", ["M267", "P58", "L858"], "the Arabian line",
        "Haplogroup J1 arose in the Near East. It is the most common paternal line in the Arabian Peninsula and is found widely in the Near East, North Africa, the Caucasus and Ethiopia, and among Jewish men of many communities.",
        [EA, SINAI, LEVANT, MESO, ARAB]),
    h!("J2", ["M172", "M410", "M67", "M12", "M102", "L26", "L24"], "the Fertile Crescent line",
        "Haplogroup J2 arose in the Near East and spread with the first farmers and later the trading peoples of the Mediterranean. It is common today in Turkey, the Caucasus, Iran, Greece, Italy and the Levant.",
        [EA, SINAI, LEVANT, MESO, ANAT, AEGEAN]),
    h!("J", ["M304", "P209", "12f2"], "the Near Eastern line",
        "Haplogroup J arose in the Near East more than 30,000 years ago. Its branches J1 and J2 spread with farming and trade around the Mediterranean, through the Caucasus and into Arabia.",
        [EA, SINAI, LEVANT, MESO]),
    h!("L", ["M20", "M61", "M11"], "the Indus line",
        "Haplogroup L is found mainly in Pakistan and India, and at lower levels in Iran, Central Asia and the Near East.",
        [EA, HORN, ARAB, IRAN, (70.0, 28.0)]),
    h!("M", ["P256", "M4", "M186"], "the line of New Guinea",
        "Haplogroup M is found mainly in New Guinea and the islands of Melanesia, carried along the old southern route through Asia to the Pacific.",
        [EA, HORN, ARAB, SASIA, SEA, SUNDA, GUINEA]),
    h!("N1c", ["M46", "TAT", "VL29", "Z1936", "L550", "L708"], "the line of the northern forests",
        "Haplogroup N-M46 (also called N1c) spread from East Asia across Siberia to the Baltic. It is the most common paternal line in Finland and among many peoples of northern Russia and Siberia, and is common in Estonia, Latvia and Lithuania.",
        [EA, HORN, ARAB, SASIA, SEA, EASIA, SIB, URAL, FINN]),
    h!("N", ["M231", "LLY22G"], "the Siberian and Uralic line",
        "Haplogroup N arose in East Asia. It spread north and west across Siberia, and is now found from China and Siberia to Finland and the Baltic.",
        [EA, HORN, ARAB, SASIA, SEA, EASIA, SIB]),
    h!("O", ["M175", "M122", "M119", "M95", "M176", "M268", "P31", "M134"], "the East Asian line",
        "Haplogroup O is the most common paternal line in East and Southeast Asia: in China, Korea, Japan, Vietnam, the Philippines and Indonesia. It spread with the rice farmers and seafarers of the region.",
        [EA, HORN, ARAB, SASIA, SEA, EASIA]),
    h!("Q", ["M242", "M3", "M346", "L54", "Z780", "M120", "M25"], "the line of Siberia and the Americas",
        "Haplogroup Q arose in Siberia or Central Asia. One branch, Q-M3, was carried across the land bridge from Siberia to Alaska more than 15,000 years ago, and it is the most common paternal line among Native peoples of North and South America.",
        [EA, HORN, ARAB, IRAN, CASIA, ALTAI, FAREAST, BERING, ALASKA, NAM, SAM]),
    h!("R-M222", ["M222"], "the line of northwest Ireland",
        "R-M222 is a branch of R-L21 that is especially common in northwest Ireland and lowland Scotland, and among families of those roots around the world.",
        [EA, HORN, ARAB, IRAN, CASIA, STEPPE, CEUR, WEUR, BRIT, NWIRE]),
    h!("R-L21", ["L21", "M529", "S145", "DF13", "DF21", "Z39589"], "the Atlantic Isles line",
        "R-L21 is a branch of R-P312 that is the most common paternal line in Ireland, Scotland, Wales and Brittany, and is common in England. Its men share an ancestor who lived about 4,500 years ago.",
        [EA, HORN, ARAB, IRAN, CASIA, STEPPE, CEUR, WEUR, BRIT]),
    h!("R-DF27", ["DF27", "S250", "Z195", "M153"], "the Iberian line",
        "R-DF27 is a branch of R-P312 that is most common in Spain and Portugal, especially in the Basque Country, and in southern France.",
        [EA, HORN, ARAB, IRAN, CASIA, STEPPE, CEUR, WEUR, IBER]),
    h!("R-U152", ["U152", "S28", "L2", "Z36"], "the Alpine line",
        "R-U152 is a branch of R-P312 that is most common in northern Italy, Switzerland, eastern France and southern Germany.",
        [EA, HORN, ARAB, IRAN, CASIA, STEPPE, CEUR, ALPS]),
    h!("R-U106", ["U106", "S21", "Z381", "Z18", "L48", "Z156"], "the North Sea line",
        "R-U106 is a branch of R-M269 that is most common around the North Sea: in the Netherlands, northern Germany, Denmark and England. It was carried to Britain by the Anglo-Saxons and later the Vikings.",
        [EA, HORN, ARAB, IRAN, CASIA, STEPPE, CEUR, NSEA]),
    h!("R-P312", ["P312", "S116"], "the Western European line",
        "R-P312 is the largest branch of R-M269 in Western Europe, from Ireland and Britain to France, Spain and Italy. Its men share an ancestor who lived nearly 5,000 years ago.",
        [EA, HORN, ARAB, IRAN, CASIA, STEPPE, CEUR, WEUR]),
    h!("R1b", ["M343", "M269", "L23", "L51", "L11", "P310", "P297", "M415"], "the Atlantic Western Europe line",
        "Haplogroup R1b is the most common paternal line in Western Europe: in Ireland, Wales, Scotland, Brittany and the Basque Country most men belong to it. Its main branch, R-M269, spread across Europe from the steppes north of the Black Sea about 4,500 to 5,000 years ago.",
        [EA, HORN, ARAB, IRAN, CASIA, STEPPE, CEUR, WEUR]),
    h!("R1a", ["M420", "M17", "M198", "M417", "Z645", "Z283", "Z282", "Z280", "M458", "Z93", "L664", "SRY10831.2"], "the Eastern European and Indo-Iranian line",
        "Haplogroup R1a is the most common paternal line in Poland, Ukraine, Belarus and Russia, and is common in Scandinavia, Central Asia, northern India and Pakistan. It spread with the herders of the steppes about 4,500 to 5,000 years ago.",
        [EA, HORN, ARAB, IRAN, CASIA, STEPPE, EEUR]),
    h!("R2", ["M479", "M124"], "the South Asian R line",
        "Haplogroup R2 is a branch of R found mainly in India, Pakistan and Sri Lanka, and in Central Asia and the Caucasus.",
        [EA, HORN, ARAB, IRAN, SASIA]),
    h!("R", ["M207", "M173", "P224"], "the line of the steppes",
        "Haplogroup R arose in Central or North Asia roughly 28,000 years ago. Its two great branches, R1a and R1b, came west with the herders of the steppes and are now the most common paternal lines across Europe.",
        [EA, HORN, ARAB, IRAN, CASIA]),
    h!("P", ["M45", "P295", "P226"], "the parent of Q and R",
        "Haplogroup P is the parent of Q and R, the lines of Siberia, the Americas and most of Europe. It is now rare in its oldest forms, found in Southeast Asia, Siberia and Central Asia.",
        [EA, HORN, ARAB, SASIA, CASIA]),
    h!("T", ["M184", "L206", "M70", "M193"], "the scattered Near Eastern line",
        "Haplogroup T is found at low levels over a wide area: the Near East, East Africa, Egypt, the Mediterranean and parts of Europe. It may have spread with early farmers.",
        [EA, SINAI, LEVANT, MESO]),
    h!("K", ["M9", "M526", "P128"], "the great Eurasian line",
        "Haplogroup K is the parent of most of the paternal lines of Asia, Europe, Oceania and the Americas, including N, O, Q and R. It arose roughly 45,000 to 50,000 years ago, probably in Asia.",
        [EA, HORN, ARAB, IRAN]),
];

/// mtDNA: the mother's mother's line.
pub(crate) const MT: &[Haplo] = &[
    h!("L0", [], "the line of southern Africa",
        "Haplogroup L0 holds the oldest branches of the human maternal tree. It is found most among the San and Khoe peoples of southern Africa, and in East Africa.",
        [EA, SAFR]),
    h!("L1", [], "the Central and West African line",
        "Haplogroup L1 is one of the oldest maternal branches, found in Central and West Africa, including among the forest peoples of the Congo basin.",
        [EA, CAFR]),
    h!("L2", [], "the West African line",
        "Haplogroup L2 is one of the most common maternal lines in Africa, especially in West Africa, and is common among African Americans.",
        [EA, SAHEL, WAFR]),
    h!("L3", [], "the mother of the lines outside Africa",
        "Haplogroup L3 arose in East Africa about 70,000 years ago. Its daughters M and N are the mothers of every maternal line outside Africa, and L3 itself is common across Africa.",
        [EA]),
    h!("L", [], "the African lines",
        "The L haplogroups are the oldest branches of the human maternal tree and are found throughout Africa. One of them, L3, is the mother of every maternal line outside Africa.",
        [EA]),
    h!("HV", [], "the Near Eastern parent of H and V",
        "Haplogroup HV arose in the Near East and is the parent of H and V, the most common maternal lines in Europe. It is found in the Near East, the Caucasus and Iran.",
        [EA, SINAI, LEVANT, ZAGROS]),
    h!("H", [], "Europe's most common line",
        "Haplogroup H is the most common maternal line in Europe: about four women in ten belong to it, more in the west. It spread through Europe after the last Ice Age, about 15,000 years ago, and again with the first farmers.",
        [EA, SINAI, LEVANT, ANAT, BALK, CEUR, WEUR]),
    h!("V", [], "the line of Iberia and the far north",
        "Haplogroup V spread from Iberia as the ice retreated about 14,000 years ago. It is most common among the Saami of northern Scandinavia and in the Basque Country and Cantabria.",
        [EA, SINAI, LEVANT, ANAT, BALK, CEUR, IBER]),
    h!("U5", [], "the line of Europe's first hunters",
        "Haplogroup U5 is one of the oldest maternal lines in Europe, carried by its hunters for more than 30,000 years. It is most common among the Saami and the Finns, and is found in roughly one European in ten.",
        [EA, SINAI, LEVANT, ANAT, BALK, CEUR, FINN]),
    h!("U6", [], "the North African line",
        "Haplogroup U6 came back into Africa from the Near East long ago. It is found mainly among the Berber peoples of North Africa and in the Canary Islands, Spain and Portugal.",
        [EA, SINAI, LEVANT, EGYPT, NAFR]),
    h!("K", [], "the Near Eastern and European line",
        "Haplogroup K is a branch of U found in the Near East, Europe and Central Asia. It is common among Ashkenazi Jews and in the Alps; the Iceman found in the Alps belonged to it.",
        [EA, SINAI, LEVANT, ANAT, BALK, ALPS]),
    h!("U", [], "the old Eurasian line",
        "Haplogroup U arose in the Near East about 50,000 years ago. Its many branches spread across Europe, North Africa, the Near East and South Asia; U5 is one of Europe's oldest lines.",
        [EA, SINAI, LEVANT, ANAT, EEUR]),
    h!("J", [], "the farmers' line",
        "Haplogroup J arose in the Near East. It is found in about one European in ten and spread into Europe with the first farmers about 8,000 years ago. It is also common in the Near East and around the Mediterranean.",
        [EA, SINAI, LEVANT, ANAT, BALK, CEUR]),
    h!("T", [], "the Fertile Crescent line",
        "Haplogroup T arose in the Near East and came into Europe with the first farmers. It is found in about one European in ten, and in the Near East, Egypt and Central Asia.",
        [EA, SINAI, LEVANT, MESO, ANAT, BALK]),
    h!("I", [], "the scattered northern line",
        "Haplogroup I is found at low levels across Europe, the Near East and Central Asia, and is a little more common in northern Europe.",
        [EA, SINAI, LEVANT, ANAT, EEUR]),
    h!("W", [], "the line between Europe and India",
        "Haplogroup W is found at low levels from Europe to the Near East, Central Asia and northern India and Pakistan.",
        [EA, SINAI, LEVANT, IRAN]),
    h!("X", [], "the line of the Near East and North America",
        "Haplogroup X is uncommon but widespread: in the Near East, the Caucasus, Europe and North Africa, and, as branch X2a, among some Native peoples of North America, such as the Ojibwe.",
        [EA, SINAI, LEVANT, CAUC]),
    h!("R", [], "the parent of most Eurasian lines",
        "Haplogroup R arose soon after the move out of Africa, about 60,000 years ago, and is the parent of most of the maternal lines of Europe and many of Asia and the Pacific.",
        [EA, HORN, ARAB, IRAN]),
    h!("N", [], "the northern daughter of L3",
        "Haplogroup N is one of the two daughters of L3 that left Africa about 60,000 years ago. Almost every maternal line in Europe and the Near East descends from it.",
        [EA, HORN, ARAB, MESO]),
    h!("A", [], "the line of Siberia and North America",
        "Haplogroup A arose in East Asia. It is common in Siberia and Chukotka, and was carried into the Americas, where it is the most common maternal line among many Native peoples of North America.",
        [EA, HORN, ARAB, SASIA, SEA, EASIA, FAREAST, BERING, ALASKA, NAM]),
    h!("B", [], "the line of the Pacific and the Andes",
        "Haplogroup B arose in East Asia. It is common in Southeast Asia, among the Polynesians, and among Native peoples of the American Southwest and the Andes.",
        [EA, HORN, ARAB, SASIA, SEA, EASIA, FAREAST, BERING, ALASKA, NAM, SAM]),
    h!("C", [], "the line of Siberia and the Americas",
        "Haplogroup C is common in Siberia and was one of the founding maternal lines of the Americas, found from Alaska to South America.",
        [EA, HORN, ARAB, SASIA, CASIA, SIB, FAREAST, BERING, ALASKA, NAM, SAM]),
    h!("D", [], "the East Asian and American line",
        "Haplogroup D is common in East Asia, Japan, Korea and Siberia, and was one of the founding maternal lines of the Americas.",
        [EA, HORN, ARAB, SASIA, SEA, EASIA, FAREAST, BERING, ALASKA, NAM, SAM]),
    h!("F", [], "the Southeast Asian line",
        "Haplogroup F is common in Southeast Asia and southern China, in Vietnam, Thailand and the Philippines.",
        [EA, HORN, ARAB, SASIA, SEA]),
    h!("G", [], "the line of the Far East",
        "Haplogroup G is found in northeast Asia: in Japan, Korea, Tibet and Kamchatka.",
        [EA, HORN, ARAB, SASIA, EASIA, FAREAST]),
    h!("Y", [], "the line of the North Pacific coast",
        "Haplogroup Y is found around the North Pacific, among the Nivkh, the Ainu and on Sakhalin.",
        [EA, HORN, ARAB, SASIA, EASIA, (142.0, 50.0)]),
    h!("Z", [], "the line of Siberia and the Saami",
        "Haplogroup Z is found in Siberia, Central Asia and northern Scandinavia, among the Saami.",
        [EA, HORN, ARAB, SASIA, EASIA, SIB, URAL]),
    h!("M", [], "the southern daughter of L3",
        "Haplogroup M is one of the two daughters of L3 that left Africa about 60,000 years ago. It is the most common maternal line in India and is widespread in East Asia, Siberia and the Americas.",
        [EA, HORN, ARAB, SASIA]),
];

fn clean(s: &str) -> String {
    s.trim().chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase()
}

/// The branch a haplogroup name belongs to, as closely as this list knows it.
/// Y-DNA names come both ways: "R-M269" (the letter and a defining SNP) or "R1b1a1b" (longhand).
pub(crate) fn find(name: &str, y: bool) -> Option<&'static Haplo> {
    let n = clean(name);
    if n.is_empty() {
        return None;
    }
    let all = if y { Y } else { MT };
    if y {
        if let Some((letter, snp)) = n.split_once('-') {
            let snp = snp.trim_start_matches('(').trim_end_matches(')');
            // the SNP itself, or a known branch name written with it ("E-V13")
            if let Some(h) = all.iter().find(|h| h.snps.iter().any(|s| s.eq_ignore_ascii_case(snp)) && h.key.starts_with(&letter[..1])) {
                return Some(h);
            }
            if let Some(h) = all.iter().find(|h| h.key.eq_ignore_ascii_case(&n)) {
                return Some(h);
            }
            return all.iter().find(|h| h.key.eq_ignore_ascii_case(letter));
        }
    }
    // longhand: the longest key the name starts with
    all.iter().filter(|h| !h.key.contains('-') && n.starts_with(&h.key.to_uppercase())).max_by_key(|h| h.key.len())
}

/// How the branches hang together: (branch, the branch it grew from), "" being the first father or
/// mother. Names that are not in the lists above (BT, CT, K2...) are in-between branches, drawn
/// small on the tree. Simplified from the published trees (ISOGG for Y-DNA, PhyloTree for mtDNA).
pub(crate) const Y_TREE: &[(&str, &str)] = &[
    ("A", ""), ("BT", ""), ("B", "BT"), ("CT", "BT"), ("DE", "CT"), ("D", "DE"), ("E", "DE"),
    ("E1b1a", "E"), ("E1b1b", "E"), ("E-M81", "E1b1b"), ("E-V13", "E1b1b"),
    ("CF", "CT"), ("C", "CF"), ("F", "CF"), ("GHIJK", "F"), ("G", "GHIJK"), ("HIJK", "GHIJK"), ("H", "HIJK"),
    ("IJK", "HIJK"), ("IJ", "IJK"), ("I", "IJ"), ("I1", "I"), ("I2", "I"), ("J", "IJ"), ("J1", "J"), ("J2", "J"),
    ("K", "IJK"), ("LT", "K"), ("L", "LT"), ("T", "LT"), ("K2", "K"), ("NO", "K2"), ("N", "NO"), ("N1c", "N"),
    ("O", "NO"), ("K2b", "K2"), ("M", "K2b"), ("P", "K2b"), ("Q", "P"), ("R", "P"), ("R1a", "R"), ("R2", "R"),
    ("R1b", "R"), ("R-U106", "R1b"), ("R-P312", "R1b"), ("R-L21", "R-P312"), ("R-M222", "R-L21"),
    ("R-DF27", "R-P312"), ("R-U152", "R-P312"),
];

pub(crate) const MT_TREE: &[(&str, &str)] = &[
    ("L", ""), ("L0", "L"), ("L1", "L"), ("L2", "L"), ("L3", "L"), ("M", "L3"), ("C", "M"), ("Z", "M"), ("D", "M"),
    ("G", "M"), ("N", "L3"), ("A", "N"), ("I", "N"), ("W", "N"), ("X", "N"), ("Y", "N"), ("R", "N"), ("B", "R"),
    ("F", "R"), ("HV", "R"), ("H", "HV"), ("V", "HV"), ("JT", "R"), ("J", "JT"), ("T", "JT"), ("U", "R"),
    ("U5", "U"), ("U6", "U"), ("K", "U"),
];

pub(crate) fn tree(y: bool) -> &'static [(&'static str, &'static str)] {
    if y { Y_TREE } else { MT_TREE }
}

/// A branch by its exact short name.
pub(crate) fn get(key: &str, y: bool) -> Option<&'static Haplo> {
    (if y { Y } else { MT }).iter().find(|h| h.key == key)
}

fn parent(key: &str, y: bool) -> Option<&'static str> {
    tree(y).iter().find(|(k, _)| *k == key).map(|(_, p)| *p)
}

/// The branches from the first father or mother down to this one, this one last.
pub(crate) fn route_down(key: &str, y: bool) -> Vec<&'static str> {
    let mut v = Vec::new();
    let mut k = tree(y).iter().find(|(c, _)| *c == key).map(|(c, _)| *c);
    while let Some(c) = k {
        if c.is_empty() || v.len() > 40 {
            break;
        }
        v.push(c);
        k = parent(c, y);
    }
    v.reverse();
    v
}

/// The main branch a step of a path names exactly ("R-L23", "L23", "M269", "HV"), without
/// guessing from the letter the way `find` does.
pub(crate) fn exact(step: &str, y: bool) -> Option<&'static Haplo> {
    let n = clean(step);
    if n.is_empty() {
        return None;
    }
    let all = if y { Y } else { MT };
    if let Some(h) = all.iter().find(|h| h.key.eq_ignore_ascii_case(&n)) {
        return Some(h);
    }
    if !y {
        return None;
    }
    let (letter, snp) = match n.split_once('-') {
        Some((l, s)) => (Some(l), s.trim_start_matches('(').trim_end_matches(')')),
        None => (None, n.as_str()),
    };
    all.iter().find(|h| h.snps.iter().any(|s| s.eq_ignore_ascii_case(snp)) && letter.is_none_or(|l| h.key.starts_with(&l[..1])))
}

/// The steps of a path pasted from a testing company's haplotree page: "R-L23 > R-L51 > R-P310",
/// one per line, or with commas or arrows between.
pub(crate) fn path_steps(s: &str) -> Vec<String> {
    s.split(|c: char| matches!(c, '>' | ',' | '\n' | '\r' | '→' | '›' | '»' | '/' | ';' | '\t'))
        .map(|x| x.trim().trim_matches(|c: char| c == '-' || c == '.' || c == ':').trim().to_string())
        .filter(|x| !x.is_empty() && x.chars().any(|c| c.is_ascii_alphanumeric()))
        .collect()
}

fn depth(h: &Haplo, y: bool) -> usize {
    route_down(h.key, y).len()
}

/// The deepest main branch for a haplogroup, using the pasted path when there is one: for
/// R-BY63399 with a path through R-L21, that is R-L21 rather than plain R.
pub(crate) fn branch_for(hap: &str, path: &str, y: bool) -> Option<&'static Haplo> {
    let from_path = path_steps(path).iter().filter_map(|s| exact(s, y)).max_by_key(|h| depth(h, y));
    let from_name = exact(hap, y).or_else(|| find(hap, y));
    match (from_path, from_name) {
        (Some(a), Some(b)) => Some(if depth(a, y) >= depth(b, y) { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// One step on the way down to a person's branch.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Step {
    pub name: String,
    /// The main branch this step is, or belongs to.
    pub main: Option<&'static Haplo>,
    /// An in-between branch of the built-in tree (BT, CT...).
    pub between: bool,
    /// Taken from the pasted path.
    pub pasted: bool,
    /// The steps between here and the next are not known.
    pub gap: bool,
}

/// Every step from the first father or mother down to the person's own branch: the built-in tree
/// as far as it goes, then the pasted path, then the haplogroup itself if it lies further down.
pub(crate) fn ladder(branch: Option<&'static Haplo>, hap: &str, path: &str, y: bool) -> Vec<Step> {
    let steps = path_steps(path);
    let built = |key: &str| -> Vec<Step> {
        route_down(key, y).into_iter().map(|k| Step { name: k.to_string(), main: get(k, y), between: get(k, y).is_none(), pasted: false, gap: false }).collect()
    };
    let mut out: Vec<Step>;
    let anchor = steps.iter().position(|s| exact(s, y).is_some());
    match (anchor, branch) {
        (Some(a), _) => {
            let first = exact(&steps[a], y).unwrap();
            out = built(first.key);
            out.pop();
            let mut last: Option<&str> = None;
            for s in &steps[a..] {
                let m = exact(s, y);
                // a run of steps inside one main branch names it once
                let main = match (m, last) {
                    (Some(h), Some(l)) if h.key == l => None,
                    (m, _) => m,
                };
                if let Some(h) = m {
                    last = Some(h.key);
                }
                out.push(Step { name: s.clone(), main, between: false, pasted: true, gap: false });
            }
        }
        (None, Some(b)) => {
            out = built(b.key);
            for s in &steps {
                out.push(Step { name: s.clone(), main: None, between: false, pasted: true, gap: false });
            }
        }
        (None, None) => {
            out = steps.iter().map(|s| Step { name: s.clone(), main: None, between: false, pasted: true, gap: false }).collect();
        }
    }
    let h = hap.trim();
    let named = |s: &Step| clean(&s.name) == clean(h) || s.main.is_some_and(|m| m.key.eq_ignore_ascii_case(h));
    if !h.is_empty() && !out.iter().any(named) && exact(h, y).is_none() {
        // the steps between are not known
        if let Some(l) = out.last_mut() {
            l.gap = true;
        }
        out.push(Step { name: h.to_string(), main: None, between: false, pasted: false, gap: false });
    }
    out
}

/// Roughly where a branch is most at home today, for colouring the tree.
pub(crate) const REGIONS: [&str; 8] = ["Africa", "Europe", "Near East", "South Asia", "East Asia", "Southeast Asia and Oceania", "Siberia and the far north", "The Americas"];

pub(crate) fn region(h: &Haplo) -> usize {
    let (lon, lat) = *h.route.last().unwrap_or(&at::EA);
    if lon < -30.0 {
        7
    } else if (lon > -20.0 && lon < 35.0 && lat < 37.0) || (lat < 15.0 && lon < 52.0) {
        0
    } else if lon < 40.0 && lat >= 37.0 {
        1
    } else if lon < 62.0 {
        2
    } else if lat < 10.0 && lon > 95.0 {
        5
    } else if lat >= 45.0 || lon > 140.0 {
        6
    } else if lon < 90.0 && lat < 35.0 {
        3
    } else {
        4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_both_ways() {
        let k = |s: &str, y: bool| find(s, y).map(|h| h.key);
        assert_eq!(k("R-M269", true), Some("R1b"));
        assert_eq!(k("R-L21", true), Some("R-L21"));
        assert_eq!(k("R-FGC11134", true), Some("R"));
        assert_eq!(k("R1b1a1b", true), Some("R1b"));
        assert_eq!(k("I-M253", true), Some("I1"));
        assert_eq!(k("E-V13", true), Some("E-V13"));
        assert_eq!(k("E1b1b1a1b1a", true), Some("E1b1b"));
        assert_eq!(k("J2a1", true), Some("J2"));
        assert_eq!(k("Q-M3", true), Some("Q"));
        assert_eq!(k("H1a1", false), Some("H"));
        assert_eq!(k("HV0a", false), Some("HV"));
        assert_eq!(k("U5b2b", false), Some("U5"));
        assert_eq!(k("K1a", false), Some("K"));
        assert_eq!(k("L3e2", false), Some("L3"));
        assert_eq!(k("", false), None);
    }

    #[test]
    fn every_route_starts_in_africa() {
        for h in Y.iter().chain(MT) {
            assert_eq!(h.route[0], EA, "{}", h.key);
            assert!(h.title.len() > 5 && h.about.len() > 60, "{}", h.key);
        }
    }

    #[test]
    fn every_branch_is_on_the_tree() {
        for y in [true, false] {
            for h in if y { Y } else { MT } {
                let r = route_down(h.key, y);
                assert_eq!(r.last(), Some(&h.key), "{} {y}", h.key);
            }
            for (k, p) in tree(y) {
                assert!(p.is_empty() || tree(y).iter().any(|(c, _)| c == p), "{k}: {p}");
            }
        }
        assert_eq!(route_down("R-M222", true).join(">"), "BT>CT>CF>F>GHIJK>HIJK>IJK>K>K2>K2b>P>R>R1b>R-P312>R-L21>R-M222");
        assert_eq!(route_down("H", false).join(">"), "L>L3>N>R>HV>H");
    }

    #[test]
    fn a_pasted_path() {
        let p = "R-L23 > R-L51 > R-P310 > R-L151 > R-P312 > R-Z290 > R-L21 > R-S552 > R-DF13 > R-BY63399";
        assert_eq!(path_steps(p).len(), 10);
        assert_eq!(path_steps("R-M269\nR-L21, R-DF13").len(), 3);
        assert_eq!(branch_for("R-BY63399", p, true).map(|h| h.key), Some("R-L21"));
        assert_eq!(branch_for("R-BY63399", "", true).map(|h| h.key), Some("R"));
        assert_eq!(branch_for("HV0d", "L3 > N > R > R0 > HV > HV0 > HV0d", false).map(|h| h.key), Some("HV"));
        assert_eq!(exact("R-BY63399", true), None);
        assert_eq!(exact("M269", true).map(|h| h.key), Some("R1b"));
        let l = ladder(branch_for("R-BY63399", p, true), "R-BY63399", p, true);
        let names: Vec<&str> = l.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names[..2], ["BT", "CT"]);
        assert_eq!(names[names.len() - 10..], path_steps(p).iter().map(|s| s.as_str()).collect::<Vec<_>>()[..]);
        assert_eq!(l.iter().find(|s| s.name == "R-L23").and_then(|s| s.main).map(|h| h.key), Some("R1b"));
        assert_eq!(l.iter().find(|s| s.name == "R-L51").and_then(|s| s.main), None);
        // no path: the main branch, a gap, then the haplogroup
        let l = ladder(find("R-BY63399", true), "R-BY63399", "", true);
        assert!(l[l.len() - 2].gap && l[l.len() - 2].name == "R");
        assert_eq!(l.last().unwrap().name, "R-BY63399");
        let l = ladder(find("H1a1", false), "H1a1", "", false);
        assert_eq!(l.last().unwrap().name, "H1a1");
    }

    #[test]
    fn regions_look_right() {
        let r = |k: &str, y: bool| REGIONS[region(get(k, y).unwrap())];
        assert_eq!(r("R-L21", true), "Europe");
        assert_eq!(r("A", true), "Africa");
        assert_eq!(r("O", true), "East Asia");
        assert_eq!(r("M", true), "Southeast Asia and Oceania");
        assert_eq!(r("J1", true), "Near East");
        assert_eq!(r("B", false), "The Americas");
    }
}
