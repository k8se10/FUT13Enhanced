"""Build the server's special-card list from a FUT 13 card spreadsheet the
player has downloaded.

    python -I tools/import_specials.py <archive.zip>

The archive holds `Players/Players/Fifa13.csv` (Name, Rtg, Pos, Card, Nation,
six numbers, Link) and `GKs/GKs/FifA13gk.csv` (the same, keeper numbers, no
Pos). The output, %APPDATA%/FUT13Enhanced/data/specials.txt, is the player's own file: neither
it nor the spreadsheet belongs in the project.

A special row is placed on a game player through its ordinary rows: an
ordinary card's rating and six numbers match the game's card database, which
is read from dumps/cards (extracted from the player's install).
"""
import collections
import csv
import io
import os
import re
import sys
import unicodedata
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.append(os.path.join(ROOT, "tools", "re"))
from t3db import Db  # noqa: E402

# Where the server keeps its files (server/blaze/src/paths.rs).
HOME = os.environ.get("FUT13ENHANCED_HOME") or os.path.join(os.environ.get("APPDATA", ""), "FUT13Enhanced")
OUTPUT = os.path.join(HOME, "data", "specials.txt")
SHEETS = (
    ("Players/Players/Fifa13.csv", ("PAC", "SHO", "PAS", "DRI", "DEF", "PHY")),
    ("GKs/GKs/FifA13gk.csv", ("DIV", "HAN", "KIC", "REF", "SPE", "POS")),
)
ORDINARY = {"bronze", "silver", "gold", "bronzerare", "silverrare", "goldrare"}
# The spreadsheet's card names to the server's types. "special" is the one
# record-breaker card.
KINDS = {
    "goldif": "totw", "silverif": "totw", "bronzeif": "totw",
    "goldblue": "tots", "silverblue": "tots", "bronzeblue": "tots",
    "motm": "motm", "toty": "toty", "special": "record",
}
MAX_VERSIONS = 15  # four bits of the card's resourceId


def fold(text):
    plain = "".join(c for c in unicodedata.normalize("NFKD", text) if not unicodedata.combining(c))
    return re.sub(r"[^a-z]+", " ", plain.lower()).strip()


def words(text):
    # Letters that don't split into a plain letter and an accent.
    return set(fold(text.translate(str.maketrans("øØłŁđÐæıß", "oOlLdDais"))).split())


def mixed_up(row):
    """Some rows of the spreadsheet join two cards: the name is not the one in
    the row's own page link. Their numbers can't be trusted."""
    slug = set(row["Link"].rstrip("/").split("/")[-1].split("-"))
    return not any(a in b or b in a for a in words(row["Name"]) for b in slug if len(a) > 1 and len(b) > 1)


def weeks(rows):
    """Page link number -> Team of the Week number. The spreadsheet's in-form
    rows run week by week, each a starting eleven then the substitutes, both
    led by a goalkeeper."""
    inform = sorted((link(row), position) for row, _, position in rows if KINDS.get(row["Card"]) == "totw")
    blocks = []
    for number, position in inform:
        if position == "GK" or not blocks or number - blocks[-1][-1] > 40:
            blocks.append([number])
        else:
            blocks[-1].append(number)
    joined = []
    for block in blocks:
        if joined and len(joined[-1]) < 16 and len(joined[-1]) + len(block) <= 24:
            joined[-1] += block
        else:
            joined.append(list(block))
    return {number: week for week, members in enumerate(joined, 1) for number in members}


def link(row):
    return int(re.search(r"/13/(\d+)/", row["Link"]).group(1))


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    cards = os.path.join(ROOT, "dumps", "cards")
    db = Db(os.path.join(cards, "cards_ng_db.db"), os.path.join(cards, "cards_ng_db-meta.xml"))
    players = list(db.rows("fcc_playercards"))
    by_id = {p["carddbid"]: p for p in players}

    def numbers(p):
        return (p["rating"],) + tuple(p[f"attribute{i}"] for i in range(1, 7))

    fingerprint = collections.defaultdict(list)
    by_name = collections.defaultdict(set)
    for p in players:
        fingerprint[numbers(p)].append(p["carddbid"])
        for name in (p["commonname"], p["lastname"], f"{p['firstname']} {p['lastname']}"):
            by_name[fold(name)].add(p["carddbid"])

    rows = []
    with zipfile.ZipFile(sys.argv[1]) as archive:
        for member, columns in SHEETS:
            text = archive.read(member).decode("utf-8-sig", "replace")
            for row in csv.DictReader(io.StringIO(text)):
                rows.append((row, (int(row["Rtg"]),) + tuple(int(row[c]) for c in columns), row.get("Pos") or "GK"))

    # (name, nation) -> the game players its ordinary rows match exactly.
    known = collections.defaultdict(set)
    for row, stats, _ in rows:
        if row["Card"] in ORDINARY and len(fingerprint.get(stats, ())) == 1:
            known[(fold(row["Name"]), row["Nation"])].add(fingerprint[stats][0])

    out, skipped, versions, seen = [], collections.Counter(), collections.Counter(), set()
    specials = [r for r in rows if r[0]["Card"] not in ORDINARY]
    # The order decides each card's version, so it must not change between runs.
    specials.sort(key=lambda r: link(r[0]))
    week = weeks(rows)
    for row, stats, position in specials:
        kind = KINDS.get(row["Card"])
        if mixed_up(row):
            skipped["name and page link disagree"] += 1
            continue
        if kind is None:
            skipped["unknown card type " + row["Card"]] += 1
            continue
        found = known.get((fold(row["Name"]), row["Nation"])) or by_name.get(fold(row["Name"]), set())
        # A special is normally at least as good as the card it upgrades; among
        # namesakes take the closest one below it. Where only one player can be
        # meant, a lower special is taken as it is (the record-breaker card).
        fits = [i for i in found if by_id[i]["rating"] <= stats[0]] or (list(found) if len(found) == 1 else [])
        if not fits:
            skipped["no game player found"] += 1
            continue
        best = max(fits, key=lambda i: (by_id[i]["rating"], -i))
        if len(fits) > 1 and sum(by_id[i]["rating"] == by_id[best]["rating"] for i in fits) > 1:
            skipped["two players could be meant"] += 1
            continue
        if kind != "record" and sum(stats[1:]) < sum(numbers(by_id[best])[1:]):
            skipped["weaker than the player's normal card"] += 1
            print(f"  weaker: {row['Name']} {row['Card']} {stats[0]} {stats[1:]} base {numbers(by_id[best])}")
            continue
        line = f"{kind}|{best}|{stats[0]}|{position}|{' '.join(map(str, stats[1:]))}"
        if line in seen:
            skipped["listed twice"] += 1
            continue
        if versions[best] == MAX_VERSIONS:
            skipped["too many versions of one player"] += 1
            continue
        versions[best] += 1
        seen.add(line)
        out.append(f"{line}|{week[link(row)]}" if kind == "totw" else line)

    head = "# Special cards from the player's own spreadsheet. Local only.\n# type|player id|rating|position|six numbers|week (Team of the Week only)\n"
    os.makedirs(os.path.dirname(OUTPUT), exist_ok=True)
    with open(OUTPUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(head + "\n".join(out) + "\n")
    print(f"wrote {len(out)} of {len(specials)} special cards to {OUTPUT}")
    print("by type:", dict(collections.Counter(line.split("|")[0] for line in out)))
    print("not used:", dict(skipped))


if __name__ == "__main__":
    main()
