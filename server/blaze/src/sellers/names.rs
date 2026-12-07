//! Club names in many languages, built from parts.
//!
//! Each language has its own football slang, made-up towns, club prefixes and
//! suffixes, nicknames in its own word order (adjective first or last, with
//! the article), "so-and-so's team" and numbered names, spelt with each
//! language's own letters (ñ, ç, ß, ö, ş, ł...), as FUT players' own club names
//! were. Russian and the others are in Latin letters. No name copies a real
//! club: the towns are invented.

use crate::market::mix;

/// The longest name made, in letters (FUT's own club names were short).
pub const LONGEST: usize = 20;

struct Lang {
    /// How often, out of the total of all weights.
    weight: u64,
    /// Whole names: slang and jokes.
    whole: &'static [&'static str],
    /// Invented towns.
    places: &'static [&'static str],
    /// Club words before a town ("Real", "FC").
    before: &'static [&'static str],
    /// Club words after a town ("Rovers"); one starting with '-' is joined
    /// without a space ("-spor"). The first three also follow a nickname.
    after: &'static [&'static str],
    /// Nickname adjectives and nouns, in plural forms that agree.
    adjs: &'static [&'static str],
    nouns: &'static [&'static str],
    /// The nickname reads "noun adjective" (Lobos Rojos), not "adjective noun".
    noun_first: bool,
    /// Article before a nickname, sometimes used ("Los"); "" for none.
    article: &'static str,
    /// A nickname of a town: `{n}` the noun, `{t}` the town; "" for none.
    of_town: &'static str,
    /// Someone's team: `{p}` from `people`, `{c}` from `crews`; "" for none.
    team_of: &'static str,
    people: &'static [&'static str],
    crews: &'static [&'static str],
}

const ENGLISH: Lang = Lang {
    weight: 30,
    whole: &[
        "Rovers FC", "Athletic 09", "Dynamo XI", "The Reds", "Park Lane", "Kop End", "Samba Stars", "Tiki Taka",
        "North Bank", "Calcio Club", "Old Boys", "Counter FC", "Galacticos", "Sunday Side", "Route One",
        "False Nine", "Catenaccio", "Wing Play", "Total FC", "Super Subs", "Clean Sheet", "Top Bins",
        "Park The Bus", "Golden Boot", "Gegenpress", "Long Ball", "Box To Box", "Back Four", "Diamond FC",
        "Hold Up Play", "Through Ball", "Near Post", "Far Post", "Bar Down", "Worldie FC", "Screamer XI",
        "Panenka", "Rabona FC", "Nutmeg United", "Step Over", "Elastico", "Rainbow Flick", "Scorpion Kick",
        "Bicycle Kick", "Hat Trick", "Brace FC", "Golden Goal", "Extra Time", "Injury Time", "Last Minute",
        "Late Winner", "Own Goal FC", "Offside Trap", "Red Card XI", "Yellow Wall", "Away End", "Home End",
        "Terrace FC", "Floodlights", "Matchday XI", "Kick Off", "Half Time", "Full Time", "Final Whistle",
        "Penalty Box", "Six Yard Box", "Centre Circle", "Corner Flag", "Touchline", "Dugout FC",
        "Bench Warmers", "Fergie Time", "Pressing Game", "Sweeper Keeper", "Libero FC", "Regista",
        "Trequartista", "Mezzala", "Number Ten", "Target Man", "Poacher FC", "Fox In The Box", "Super Sub",
        "Wonderkids", "Youth Academy", "Pack Luck", "Walkout FC", "In Form", "Buy Now", "Snipers FC",
        "Trade Pile", "Bid War", "Quick Sell", "Chemistry XI", "Full Chem", "Perfect Link", "Hybrid FC",
        "Squad Builders", "Div One", "Cup Runners", "Title Race", "Relegation FC", "Promotion Push",
        "Treble Winners", "Double Winners", "Invincibles", "Underdogs", "Giant Killers", "Dark Horses",
        "Sunday League", "Five A Side", "Jumpers For Posts", "Muddy Boots", "Shin Pads", "Astro Turf",
        "Wet Tuesday", "Cold Night", "Boxing Day", "Derby Day", "Tap In", "Header FC", "Volley FC",
        "Cheeky Chip", "Toe Poke", "Hoof It", "Row Z", "Out Of Contract", "Free Agents", "Loan Army",
        "Transfer Window", "Deadline Day", "Silly Season", "Golden Oldies", "Pub Team", "Kebab FC",
        "Pie And Mash", "Half Time Oranges", "Magic Sponge", "Early Bath", "Hairdryer", "Brick Wall",
        "No Look Pass", "One Touch", "Two Footed", "Weak Foot", "Five Star Skills", "Pace Abuse",
    ],
    places: &[
        "Ashford", "Kingsbury", "Elmwood", "Harrowgate", "Millbrook", "Stonebridge", "Westfield", "Northwick",
        "Eastleigh", "Riverside", "Hillcrest", "Oakfield", "Redhill", "Blackwater", "Whitecliff", "Greenvale",
        "Bramley", "Thornbury", "Fairhaven", "Lakeside", "Marston", "Brookfield", "Clayton", "Dunmore",
        "Avondale", "Hartley", "Linton", "Mossley", "Norbury", "Pendle", "Quarry Bank", "Radley", "Selby",
        "Tilbury", "Upton", "Wexley", "Yardley", "Alderley", "Brampton", "Carlow", "Dalton", "Easton",
        "Fenwick", "Garston", "Holbeck", "Jarrow", "Kendal", "Langley", "Medway", "Orton", "Padstow",
        "Ramsey", "Saltash", "Ulverston", "Ventnor", "Wigston", "Aldmere", "Bexwell", "Corbridge", "Dunholm",
        "Elsdon", "Farnley", "Glenmore", "Hawick", "Inverlee", "Kirkham", "Lochside", "Nairn", "Portlee",
        "Rosedale", "Strathmore", "Wolvercote", "Ashbourne", "Barnwell", "Coldstream", "Deepdale", "Edgeley",
        "Foxhall", "Grimsdale", "Hollins", "Ironbridge", "Kettlewell", "Longmoor", "Middlemarch", "Netherby",
        "Oldcastle", "Pinewood", "Queensferry", "Rushden", "Sandbach", "Thrapston", "Underhill", "Wetherby",
    ],
    before: &["FC", "AFC", "Real", "Sporting", "Athletic", "Inter", "Dynamo", "Racing", "Royal", "United", "Club"],
    after: &[
        "FC", "AFC", "United", "City", "Town", "Rovers", "Rangers", "Wanderers", "Athletic", "Albion", "Villa",
        "Celtic", "Harriers", "Academy", "Borough", "County", "Orient", "Argyle", "Thistle", "Swifts",
        "Victoria", "Olympic", "XI", "Utd", "Juniors", "Vets", "Reserves", "Colts", "Casuals", "Saints",
        "Athletico", "Corinthians", "Alexandra", "Hotspur", "Wednesday", "Rovers XI", "Amateurs", "Sports",
    ],
    adjs: &[
        "Red", "Blue", "Black", "White", "Golden", "Silver", "Green", "Claret", "Amber", "Crimson", "Scarlet",
        "Royal", "Iron", "Steel", "Bronze", "Emerald", "Navy", "Sky Blue", "Purple", "Orange", "Dark", "Wild",
        "Mighty", "Flying", "Roaring", "Fearless", "Brave", "Proud", "Young", "Old", "Northern", "Southern",
        "Eastern", "Western", "Coastal", "Highland", "Lowland", "Midnight", "Thunder", "Raging", "Rapid",
        "Savage", "Lucky", "Crazy", "Furious", "Silent", "Electric", "Atomic", "Cosmic", "Burning",
    ],
    nouns: &[
        "Lions", "Tigers", "Wolves", "Eagles", "Hawks", "Foxes", "Bears", "Bulls", "Stags", "Rams", "Owls",
        "Magpies", "Robins", "Swans", "Seagulls", "Hornets", "Wasps", "Bees", "Panthers", "Jaguars", "Falcons",
        "Ravens", "Crows", "Badgers", "Otters", "Sharks", "Dolphins", "Vipers", "Cobras", "Dragons", "Griffins",
        "Knights", "Spartans", "Titans", "Warriors", "Gladiators", "Vikings", "Pirates", "Raiders", "Rebels",
        "Saints", "Pilgrims", "Monks", "Mariners", "Sailors", "Miners", "Millers", "Potters", "Cobblers",
        "Hatters", "Blades", "Gunners", "Cannons", "Rockets", "Comets", "Stars", "Meteors", "Lightning",
        "Hurricanes", "Cyclones", "Phoenix", "Kings", "Royals", "Barons", "Dukes", "Bandits", "Outlaws",
    ],
    noun_first: false,
    article: "The",
    of_town: "{t} {n}",
    team_of: "{p}'s {c}",
    people: &[
        "Dave", "Mike", "Tom", "Sam", "Joe", "Ben", "Jack", "Dan", "Chris", "Matt", "Rob", "Steve", "Paul",
        "Gaz", "Kev", "Lee", "Jon", "Rich", "Andy", "Nick", "Liam", "Ryan", "Jamie", "Callum", "Kyle", "Josh",
        "Connor", "Harry", "Alfie", "Charlie", "Ollie", "Billy", "Danny", "Tony", "Frank", "Gary", "Neil",
    ],
    crews: &["XI", "Squad", "Boys", "Men", "Army", "Crew", "Gang", "Team", "Side", "Lads", "Allstars", "Mob"],
};

const SPANISH: Lang = Lang {
    weight: 12,
    whole: &[
        "El Caño", "La Peña", "Los Cañoneros", "El Golazo Del Año",
        "Los Galácticos", "La Remontada", "Golazo FC", "La Pausa", "El Bunker", "Los Cracks", "La Garra",
        "Los Pibes", "La Cantera", "El Clásico", "Contragolpe", "La Volea", "El Pelotazo", "Los Invencibles",
        "Los Canteranos", "La Rabona", "El Toque", "La Gambeta", "Chilena FC", "La Vaselina", "El Taconazo",
        "Los Fenómenos", "La Pizarra", "El Banquillo", "Tiki Taka CF", "Juego Bonito", "La Pachanga",
        "El Potrero", "Fútbol Total", "Los Suplentes", "El Descuento", "La Prórroga", "Los Veteranos",
        "Garra Charrúa", "El Área Chica", "La Escuadra", "Los Goleadores", "El Enganche", "Los Carrileros",
        "Fuera de Juego", "Tarjeta Roja", "El Mister", "La Hinchada", "La Barra", "El Murciélago",
    ],
    places: &[
        "Cañada Honda", "Peñarroja", "Montaña Clara", "Logroñal",
        "Villaverde", "Montealto", "San Bernardo", "Puerto Claro", "Valdemar", "Torreblanca", "Castillejo",
        "Riosol", "Alcantar", "Santa Rosa", "Villamar", "Fuentenueva", "Pradera", "Aguaviva", "Monteluz",
        "Sierra Alta", "Valleoscuro", "Campoalegre", "Lomaverde", "Rincón", "Arroyo Seco", "Playa Honda",
        "San Telmo Sur", "Las Palmeras", "Robledo", "Miralrío", "Torrecampo", "Cerro Azul", "Barranco",
        "Vegaclara", "El Mirador", "Puertollano Sur", "Villafria", "Laguna Real", "Castronuevo",
    ],
    before: &["CD", "CF", "UD", "SD", "Real", "Atlético", "Deportivo", "Racing", "Unión", "Club", "Sporting", "Juventud"],
    after: &["CF", "FC", "Club", "Juniors", "Unido", "Atlético", "City", "Deportivo"],
    adjs: &["Rojos", "Negros", "Blancos", "Dorados", "Bravos", "Salvajes", "Valientes", "Azules", "Verdes", "Locos", "Feroces", "Indomables", "Plateados", "Oscuros"],
    nouns: &["Lobos", "Leones", "Toros", "Halcones", "Tigres", "Piratas", "Guerreros", "Diablos", "Dragones", "Águilas", "Gallos", "Reyes", "Gigantes", "Caballeros", "Pumas", "Jaguares", "Tiburones", "Cuervos", "Zorros", "Osos"],
    noun_first: true,
    article: "Los",
    of_town: "{n} de {t}",
    team_of: "{c} de {p}",
    people: &["Pablo", "Diego", "Carlos", "Luis", "José", "Javi", "Dani", "Sergio", "Álvaro", "Raúl", "Nacho", "Pepe", "Santi", "Rodri", "Mateo", "Lucas", "Hugo", "Iker", "Fede", "Juanma"],
    crews: &["Los Chicos", "La Banda", "El Equipo", "Los Amigos", "La Peña", "Los Cracks"],
};

const PORTUGUESE: Lang = Lang {
    weight: 9,
    whole: &[
        "Golaço FC", "Raça FC", "Os Cascudões", "Tabelinha FC",
        "Joga Bonito", "Jogo Bonito", "Ginga FC", "Os Craques", "Pedalada", "Chapéu FC", "Os Meninos",
        "Futebol Arte", "A Pelada", "Os Boleiros", "Várzea FC", "Bicicleta FC", "Os Fominhas", "Drible FC",
        "Caneta FC", "Lambreta", "Elastico FC", "Os Artilheiros", "Gol de Placa", "A Virada", "Os Reservas",
        "Futsal FC", "Cobra Criada", "Os Perebas", "Bola na Rede", "Pé de Obra", "Os Matadores",
        "Banco de Reservas", "Pelada da Rua", "Os Moleques", "Bola Murcha", "Tiki Taka EC", "Os Fenômenos",
    ],
    places: &[
        "Vila Nova", "Porto Alto", "São Bento", "Rio Claro", "Boa Vista Sul", "Santa Luzia", "Campo Verde",
        "Alto Alegre", "Pedra Branca", "Lagoa Azul", "Serra Negra", "Vale Verde", "Monte Belo", "Ribeira",
        "Água Branca", "Pinhal", "Praia Grande", "Bela Vista", "Nova Esperança", "Ponte Velha", "Santo Amaro",
        "Barra Alta", "Morro Azul", "Vila Rica", "Cruzeiro Sul", "Rio Fundo", "Arraial", "Campinas Sul",
    ],
    before: &["SC", "CD", "EC", "Sporting", "União", "Acadêmica", "Desportivo", "Clube", "Atlético", "Grêmio", "Associação", "Esporte"],
    after: &["FC", "EC", "SC", "Futebol", "Clube", "Juniores", "Atlético", "Esporte"],
    adjs: &["Vermelhos", "Negros", "Brancos", "Dourados", "Bravos", "Selvagens", "Azuis", "Verdes", "Loucos", "Ferozes", "Valentes"],
    nouns: &["Leões", "Falcões", "Dragões", "Lobos", "Tigres", "Touros", "Guerreiros", "Piratas", "Reis", "Gigantes", "Diabos", "Galos", "Jacarés", "Tubarões", "Corvos", "Ursos", "Cavaleiros", "Gaviões"],
    noun_first: true,
    article: "Os",
    of_town: "{n} de {t}",
    team_of: "{c} do {p}",
    people: &["Bruno", "Tiago", "Rui", "João", "Pedro", "André", "Diogo", "Rafa", "Gui", "Lucas", "Thiago", "Neto", "Caio", "Igor", "Vitor", "Duda"],
    crews: &["A Turma", "Os Meninos", "O Time", "A Galera", "Os Parceiros", "O Bonde"],
};

const ITALIAN: Lang = Lang {
    weight: 9,
    whole: &[
        "Il Trequartista", "La Bomba", "I Fenomeni", "La Grinta", "Il Muro", "Contropiede", "Il Fantasista",
        "Zona Mista", "La Rovesciata", "Il Bomber", "La Panchina", "I Mister", "Calcetto FC", "Il Regista",
        "Fuorigioco", "Cartellino Rosso", "La Curva", "Gli Ultras", "Il Cucchiaio", "Tiki Calcio", "Il Libero",
        "La Sforbiciata", "Il Pallonetto", "Gol al Volo", "I Bidoni", "La Riserva", "Il Derby", "Lo Scudetto",
        "Il Mercato", "La Melina", "Il Golazo", "I Panchinari", "Calcio Totale", "La Zona", "Il Tunnel",
    ],
    places: &[
        "Città Alta", "Sant'Elia Nuova", "Pontevecchio",
        "Monteverde", "Villanova", "Castelnuovo", "Rocca Alta", "Pietrasanta Sud", "Borgo Fiume", "Valfredda",
        "Sanmarco", "Torrebella", "Colleverde", "Fontanella", "Porto Chiaro", "Campobello", "Roccalta",
        "Montefosco", "Castelfranco Sud", "Lagoscuro", "Valbruna", "Pratofiorito", "Serravalle Nord",
        "Acquaviva", "Montebello", "Poggio Alto", "Belvedere", "Casalnuovo", "Riva Bassa",
    ],
    before: &["AC", "AS", "US", "SS", "Virtus", "Pro", "Sporting", "Polisportiva", "Atletico", "Inter", "Unione", "Real"],
    after: &["Calcio", "FC", "1909", "1920", "Sport", "United", "Juniores", "Club"],
    adjs: &["Rossi", "Neri", "Bianchi", "Azzurri", "Dorati", "Selvaggi", "Feroci", "Verdi", "Pazzi", "Grigi", "Fieri", "Viola"],
    nouns: &["Lupi", "Leoni", "Tori", "Falchi", "Diavoli", "Corsari", "Guerrieri", "Draghi", "Pirati", "Cavalieri", "Briganti", "Giganti", "Titani", "Grifoni", "Corvi", "Galli", "Cinghiali", "Puma"],
    noun_first: true,
    article: "I",
    of_town: "{n} di {t}",
    team_of: "{c} di {p}",
    people: &["Marco", "Luca", "Gianni", "Paolo", "Andrea", "Matteo", "Fabio", "Simone", "Davide", "Ale", "Fede", "Toto", "Ciro", "Enzo", "Pippo", "Beppe"],
    crews: &["La Banda", "I Ragazzi", "La Squadra", "Gli Amici", "La Ciurma", "Il Gruppo"],
};

const FRENCH: Lang = Lang {
    weight: 9,
    whole: &[
        "Les Bleuets", "Le Contre", "La Lucarne", "Les Crampons", "Le Petit Pont", "La Remontée", "Les Cadors",
        "Les Copains", "Le Coup Franc", "La Talonnade", "Le Mur", "Les Titis", "La Panenka", "Le Grand Pont",
        "Les Remplaçants", "La Reprise", "Le Hors-Jeu", "Carton Rouge", "Les Ultras", "La Feinte",
        "Le Coup du Sombrero", "Les Gones", "Les Minots", "La Frappe", "Le Doublé", "La Volée", "Les Pros",
        "Foot Total", "Le Banc", "Les Mercenaires", "La Talonnette", "Les Seniors", "La Surface",
    ],
    places: &[
        "Saint Roch", "Valmont", "Beaulieu", "Montclair", "Rochefort Sud", "Clairval", "Bellerive", "Fontaine",
        "Mirabeau", "Villeneuve Sud", "Champlain", "Roquebrune", "Belcastel", "Pont Neuf", "Hautecour",
        "Bois Joli", "Morteau Sud", "Lac Vert", "Vallon", "Saint Clair", "Montagnac", "Rivière Noire",
        "Châteaublanc", "Beaumont Sud", "Plaine Haute",
    ],
    before: &["FC", "AS", "SC", "Olympique", "Stade", "Racing", "US", "AJ", "RC", "Étoile", "Union", "Entente", "Sporting", "Athletic"],
    after: &["FC", "Athletic", "Sports", "Foot", "Olympique", "United", "Club", "Académie"],
    adjs: &["Dorés", "Enragés", "Noirs", "Rouges", "Blancs", "Bleus", "Verts", "Sauvages", "Fous", "Braves", "Gris", "Terribles", "Fiers", "Volants"],
    nouns: &["Loups", "Lions", "Aigles", "Taureaux", "Corsaires", "Guerriers", "Faucons", "Dragons", "Pirates", "Chevaliers", "Renards", "Ours", "Requins", "Corbeaux", "Diables", "Tigres", "Coqs"],
    noun_first: true,
    article: "Les",
    of_town: "{n} de {t}",
    team_of: "{c} de {p}",
    people: &["Pierre", "Yann", "Théo", "Hugo", "Lucas", "Nico", "Max", "Antoine", "Julien", "Kevin", "Bastien", "Mehdi", "Karim", "Moussa", "Seb", "Fabien"],
    crews: &["Les Potes", "La Bande", "Les Gars", "L'Équipe", "Les Copains", "La Team"],
};

const GERMAN: Lang = Lang {
    weight: 9,
    whole: &[
        "Torjäger", "Die Bolzplatzhelden", "Fußballzauber", "Die Rasenmäher",
        "Die Elf", "Kampfgeist", "Bolzplatz FC", "Flutlicht", "Gegenpressing", "Abseitsfalle", "Kopfball FC",
        "Die Knipser", "Die Ultras", "Kreisliga", "Sonntagself", "Die Kicker", "Doppelpass", "Steilpass",
        "Strafraum", "Ehrenrunde", "Die Ersatzbank", "Tor des Monats", "Abstiegskampf", "Aufsteiger",
        "Pokalhelden", "Die Altherren", "Fußballgott", "Kampfschwein", "Blutgrätsche", "Die Bolzer",
        "Freistoß FC", "Elfmeter", "Nachspielzeit", "Viererkette", "Die Wadenbeißer", "Torfabrik",
        "Die Bankdrücker", "Ballzauber", "Der Kaiser XI",
    ],
    places: &[
        "Nordheim", "Waldberg", "Rosenthal", "Lindau", "Bergfeld", "Heidenau", "Steinbach", "Tannenhof",
        "Eichwald", "Felsheim", "Sonnenberg", "Hohenstein", "Kirchdorf", "Wiesental", "Altenburg",
        "Lichtenau", "Mittelberg", "Ostheim", "Rotenfels", "Schwarzbach", "Unterwald", "Weißenstein",
        "Grafenau", "Birkenfeld", "Falkenberg",
    ],
    before: &["FC", "SV", "VfB", "VfL", "TSV", "SpVgg", "Eintracht", "Borussia", "Fortuna", "Union", "Rot-Weiß", "Blau-Weiß", "Alemannia", "Viktoria", "Preußen", "Germania", "SC", "TuS"],
    after: &["04", "05", "09", "1860", "1899", "FC", "United", "Kickers", "Amateure", "II"],
    adjs: &["Grüne", "Kühne", "Mächtige", "Rote", "Schwarze", "Weiße", "Goldene", "Wilde", "Blaue", "Starke", "Tapfere", "Junge", "Alte", "Eiserne", "Stolze", "Dunkle", "Große", "Schnelle"],
    nouns: &["Löwen", "Bären", "Wölfe", "Füchse", "Adler", "Falken", "Tiger", "Bullen", "Raben", "Haie", "Drachen", "Piraten", "Ritter", "Wikinger", "Panther", "Stiere", "Hirsche", "Greifen", "Titanen", "Rebellen", "Teufel", "Kobras", "Krieger"],
    noun_first: false,
    // "Die" would need the weak ending (Die Roten Adler).
    article: "",
    of_town: "{t}er {n}",
    team_of: "{p}s {c}",
    people: &["Jonas", "Lukas", "Felix", "Max", "Leon", "Tim", "Jan", "Niklas", "Basti", "Flo", "Tobi", "Kai", "Sven", "Uwe", "Jens", "Dennis"],
    crews: &["Elf", "Truppe", "Jungs", "Mannschaft", "Bande", "Team"],
};

const DUTCH: Lang = Lang {
    weight: 5,
    whole: &[
        "Totaalvoetbal", "De Kampioenen", "Panna FC", "Het Pleintje", "De Spitsen", "Zondagsvoetbal",
        "De Ballenjongens", "Oranje Boven", "Kopbal FC", "De Buitenspelers", "De Reserves", "Het Elftal",
        "De Kelderklasse", "Hakbal FC", "Omhaal FC", "De Tegenaanval", "Strafschop", "De Zaterdagploeg",
    ],
    places: &["Waterdam", "Hoogeveld", "Lindedorp", "Zandvoort Oost", "Bergenhout", "Rietveld", "Molenwijk", "Dijkhuizen", "Vlietstad", "Heidebeek", "Kruisdorp", "Ooststrand"],
    before: &["FC", "SC", "VV", "SV", "Quick", "Sparta", "Rapid", "Velocitas", "Victoria", "Hercules"],
    after: &["Boys", "FC", "Combinatie", "United", "Vooruit", "Zaterdag"],
    adjs: &["Rode", "Zwarte", "Witte", "Gouden", "Wilde", "Blauwe", "Oranje", "Snelle", "Dappere", "Groene"],
    nouns: &["Leeuwen", "Wolven", "Adelaars", "Valken", "Tijgers", "Stieren", "Piraten", "Ridders", "Draken", "Haaien", "Beren", "Vossen"],
    noun_first: false,
    article: "De",
    of_town: "{t} {n}",
    team_of: "Team {p}",
    people: &["Bram", "Daan", "Sem", "Ruud", "Joep", "Thijs", "Stijn", "Kees", "Pim", "Bas", "Jesse", "Niels"],
    crews: &[""],
};

const TURKISH: Lang = Lang {
    weight: 4,
    whole: &[
        "Gol Makinesi", "Rüzgar FC", "Fırtına Spor", "Yıldızlar", "Kartal Yuvası", "Aslan Pençesi",
        "Mahalle Spor", "Halı Saha FC", "Tiki Taka Spor", "Kaleci Yok", "Ofsayt FC", "Rovesata Spor",
        "Gol Kralları", "Yedekler FC", "Tribün Spor",
    ],
    places: &["Karadere", "Yeşilköy", "Akçay", "Denizli Yeni", "Kocatepe", "Sarıkaya", "Gökova", "Bayırlı", "Kuzeykent", "Altintepe", "Çiftlik", "Yeniköy"],
    before: &["FK"],
    after: &["-spor", " Spor", " SK", " Gücü", " İdman Yurdu", " Belediye"],
    adjs: &["Kara", "Kırmızı", "Sarı", "Beyaz", "Mavi", "Yeşil", "Altın", "Deli", "Cesur", "Fırtına"],
    nouns: &["Kartallar", "Aslanlar", "Kurtlar", "Kaplanlar", "Şahinler", "Boğalar", "Ejderler", "Korsanlar", "Şimşekler"],
    noun_first: false,
    article: "",
    of_town: "{t} {n}",
    team_of: "{p}'nin {c}",
    people: &["Emre", "Burak", "Mert", "Can", "Arda", "Kerem", "Ozan", "Hakan", "Selim", "Barış"],
    crews: &["Takımı", "Ekibi", "Çocukları"],
};

const POLISH: Lang = Lang {
    weight: 3,
    whole: &["Drużyna Marzeń", "Podwórko FC", "Gol Gol Gol", "Orlik FC", "Wielka Gra", "Kopacze", "Rezerwa FC", "Pilkarze", "Spalony FC", "Karny FC", "Niedzielna Liga"],
    places: &["Zielonka", "Brzozowo", "Leśna Góra", "Kamionka", "Dębowiec", "Grabowo", "Sosnówka", "Jeziorany Nowe", "Wierzbica", "Borowiec"],
    before: &["KS", "MKS", "GKS", "LKS", "Polonia", "Zryw", "Iskra", "Orzeł", "Sparta", "Unia", "Start", "Olimpia"],
    after: &["FC", "Team", "United"],
    adjs: &["Czarne", "Czerwone", "Białe", "Złote", "Dzikie", "Szybkie", "Dumne", "Zielone"],
    nouns: &["Wilki", "Orły", "Lwy", "Sokoły", "Byki", "Smoki", "Rekiny", "Tygrysy", "Kruki", "Pantery"],
    noun_first: false,
    article: "",
    // "Wilki z Zielonki" needs the town's case ending.
    of_town: "",
    team_of: "Drużyna {p}",
    people: &["Kuby", "Bartka", "Piotrka", "Tomka", "Marka", "Kamila", "Pawła", "Łukasza"],
    crews: &[""],
};

const SWEDISH: Lang = Lang {
    weight: 3,
    whole: &["Bollkallarna", "Lilla Laget", "Gamla Gardet", "Bollklubben", "Söndagsligan", "Frisparken", "Reservlaget", "Korpen FC", "Hörnan FC"],
    places: &["Bergby", "Sjövik", "Lindholm", "Ekdala", "Norrby", "Strandvik", "Granby", "Östervik", "Hagaby", "Tallbacka"],
    before: &["IFK", "IF", "BK", "FF", "IK", "GIF", "Sportklubb"],
    after: &[" IF", " BK", " FF", " IK", " GoIF", " SK", "-s IF", "-s BK"],
    adjs: &["Svarta", "Röda", "Vita", "Gula", "Vilda", "Gyllene", "Blå", "Modiga"],
    nouns: &["Vargar", "Lejon", "Örnar", "Tjurar", "Drakar", "Vikingar", "Falkar", "Björnar", "Korpar"],
    noun_first: false,
    article: "",
    of_town: "{t} {n}",
    team_of: "{p}s {c}",
    people: &["Erik", "Lars", "Nils", "Olle", "Johan", "Anders", "Linus", "Viktor", "Emil", "Oscar"],
    crews: &["Lag", "Gang", "Grabbar", "Elva"],
};

const RUSSIAN: Lang = Lang {
    weight: 3,
    whole: &["Zvezda", "Shtorm", "Molniya", "Vympel", "Burevestnik", "Futbolisty", "Zapasnye", "Udar FC", "Pobeda XI", "Rakete FC", "Metel", "Vikhr"],
    places: &["Krasnogorsk Sever", "Belovodsk", "Lesnoy", "Zarechny", "Sosnovka", "Ozersk Yug", "Kamensk Novy", "Gornoye", "Pribrezhny", "Yasnogorsk"],
    before: &["FK", "Dinamo", "Spartak", "Lokomotiv", "Torpedo", "Krylia", "Sokol", "Rotor", "Metallurg", "Khimik", "Neftyanik", "Avangard"],
    after: &["FK", "City", "Yunost"],
    adjs: &["Krasnye", "Chernye", "Belye", "Zolotye", "Dikie", "Sinie", "Bystrye", "Smelye"],
    nouns: &["Volki", "Medvedi", "Orly", "Tigry", "Sokoly", "Drakony", "Byki", "Barsy", "Rysi"],
    noun_first: false,
    article: "",
    of_town: "",
    team_of: "Komanda {p}",
    people: &["Ivana", "Sashi", "Dimy", "Kosti", "Mishi", "Vani", "Lyokhi", "Seryogi"],
    crews: &[""],
};

const OTHERS: Lang = Lang {
    weight: 4,
    whole: &[
        "Hvězdy FC", "Sokoły FC", "Ördögök", "Csillagok", "Ølstjerner", "Ísbirnir", "Kartallar FC",
        "Kaze FC", "Raijin", "Sakura XI", "Kitsune FC", "Ryu FC", "Kaminari", "Yuki FC", "Hoshi United",
        "Horangi FC", "Byeol FC", "Al Nujoom", "Al Suqoor", "Al Nisoor", "Al Fursan", "Al Asood", "Al Barq",
        "Nyota FC", "Simba XI", "Tembo FC", "Chui FC", "Aetos FC", "Lykoi FC", "Keravnos", "Astrapi FC",
        "Orlovi FC", "Vukovi FC", "Sokolovi", "Munja FC", "Hvězda FC", "Blesk FC", "Csillag FC", "Farkasok",
        "Tähti FC", "Susi FC", "Úlfar FC", "Stormur", "Bintang FC", "Harimau FC", "Garuda XI", "Sao FC",
    ],
    places: &[],
    before: &[],
    after: &[],
    adjs: &[],
    nouns: &[],
    noun_first: false,
    article: "",
    of_town: "",
    team_of: "",
    people: &[],
    crews: &[],
};

const LANGS: [&Lang; 12] = [
    &ENGLISH, &SPANISH, &PORTUGUESE, &ITALIAN, &FRENCH, &GERMAN, &DUTCH, &TURKISH, &POLISH, &SWEDISH, &RUSSIAN, &OTHERS,
];

/// Club `n`'s name.
pub fn name(n: u64) -> String {
    // A few tries for a short enough name; whole names nearly always are.
    for attempt in 0..8u64 {
        let h = mix(n ^ attempt << 40 ^ 0x4E414D45);
        let name = made(h);
        if !name.is_empty() && name.chars().count() <= LONGEST {
            return name;
        }
    }
    let short: Vec<&str> = ENGLISH.whole.iter().copied().filter(|w| w.chars().count() <= LONGEST).collect();
    short[(mix(n) % short.len() as u64) as usize].to_string()
}

fn made(h: u64) -> String {
    let total: u64 = LANGS.iter().map(|l| l.weight).sum();
    let mut roll = h % total;
    let mut lang = &ENGLISH;
    for l in LANGS {
        if roll < l.weight {
            lang = l;
            break;
        }
        roll -= l.weight;
    }
    let r = mix(h);
    let at = |list: &'static [&'static str], shift: u32| -> &'static str {
        if list.is_empty() { "" } else { list[((r >> shift) % list.len() as u64) as usize] }
    };
    // Two digits, as a year or a number: 69 to 99, or 00 to 13.
    let year = || {
        let y = (r >> 50) % 45;
        format!("{:02}", if y < 31 { 69 + y } else { y - 31 })
    };
    let nickname = || {
        let (a, n) = (at(lang.adjs, 8), at(lang.nouns, 20));
        let pair = if lang.noun_first { format!("{n} {a}") } else { format!("{a} {n}") };
        if !lang.article.is_empty() && r >> 40 & 1 == 0 { format!("{} {pair}", lang.article) } else { pair }
    };
    let joined = |town: &str, word: &str| match word.strip_prefix('-') {
        Some(rest) => format!("{town}{rest}"),
        None if word.starts_with(' ') => format!("{town}{word}"),
        None => format!("{town} {word}"),
    };
    let name = match (r >> 32) % 100 {
        _ if lang.places.is_empty() => at(lang.whole, 8).to_string(),
        0..18 => at(lang.whole, 8).to_string(),
        18..34 => joined(at(lang.places, 8), at(lang.after, 20)),
        34..48 => format!("{} {}", at(lang.before, 8), at(lang.places, 20)),
        48..64 => nickname(),
        64..74 => lang.of_town.replace("{n}", at(lang.nouns, 8)).replace("{t}", at(lang.places, 20)),
        // Only a language's first three suffixes suit a nickname (Adler 04).
        74..80 => match at(&lang.after[..lang.after.len().min(3)], 20) {
            w if w.starts_with('-') => nickname(),
            w => format!("{} {}", at(lang.nouns, 8), w.trim_start()),
        },
        80..88 => lang.team_of.replace("{p}", at(lang.people, 8)).replace("{c}", at(lang.crews, 20)),
        88..94 => format!("{} {}", at(lang.places, 8), year()),
        _ => format!("{} {}", at(lang.nouns, 8), year()),
    };
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn thousands_of_names_in_many_languages_all_short_and_safe() {
        let names: Vec<String> = (0..50_000).map(name).collect();
        let different: HashSet<&String> = names.iter().collect();
        assert!(different.len() > 15_000, "only {} different names", different.len());
        for n in &different {
            assert!(!n.is_empty() && n.chars().count() <= LONGEST, "{n:?}");
            assert!(n.chars().all(|c| c.is_alphanumeric() || " '-".contains(c)), "{n:?}");
        }
        // Every language's own words turn up.
        for word in ["Los ", " de ", " di ", "Les ", "Die ", "spor", "Drużyna", " IF", "Dinamo", "Al ", "ß", "ñ", "ç", "ö", "ş", "ł"] {
            assert!(names.iter().any(|n| n.contains(word)), "no name with {word:?}");
        }
    }

    #[test]
    fn lists_hold_no_unsafe_or_overlong_words() {
        for lang in LANGS {
            let lists = [lang.whole, lang.places, lang.before, lang.after, lang.adjs, lang.nouns, lang.people, lang.crews];
            for word in lists.iter().flat_map(|l| l.iter()) {
                assert!(word.chars().all(|c| c.is_alphanumeric() || " '-".contains(c)), "{word:?}");
            }
        }
    }
}
