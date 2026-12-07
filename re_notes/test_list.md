# Test list for the next session

Written 2026-12-07. Everything here is built and passes its tests but has not
been seen in the game. Work down the list and note for each item what you
saw; a phone photo of anything odd helps. Then tell Claude "tested", and it
reads the logs.

## Before starting

1. Close FIFA 13.
2. Copy the new DLL over the old one (the copy in the game folder is from
   14:22 on 2026-12-07 and lacks today's work):
   `Copy-Item "D:\FUT 13\loader\build\dinput8.dll" "D:\FIFA 13\Game\" -Force`
3. Don't start `blaze.exe`: the server runs inside the game and would lose
   its ports.
4. Start FIFA 13.

## 1. Getting in

- [ ] The start screen connects with no "can't connect to EA server".
- [ ] Ultimate Team opens to the hub, and your club is still there.
- [ ] `%APPDATA%\FUT13Enhanced\logs\loader.log` says EA's names were
      "answered with this PC". If it does, the hosts block can be removed
      (`tools\hosts_redirect.ps1 -Action remove`, elevated).

## 2. Transfer market (today's work)

- [ ] Search for players: results appear, with prices that look sensible
      (quick silvers and fast players cost more).
- [ ] **Seller names:** open several listings and look at the seller's club.
      Accented names should show their letters: Rot-Weiß, Tubarões,
      Şahinler, Drużyna Łukasza, Tým Honzy, Kőfalui Kinizsi, De Vilde Bjørne.
      Note any letter that shows as a box, a blank or `?`.
- [ ] **Russian and Japanese names** (rarer, keep browsing): Красные Драконы,
      ФК Беловодск, タカシのチーム, 北山イーグルス. Do they show, and do they
      fit the box?
- [ ] **Founding dates:** seller clubs show "established" dates from 2009 up
      to the last few weeks.
- [ ] The same listing shows the same seller each time it's opened.
- [ ] Your own listing shows your club's real founding date, not 2012.
- [ ] Bid on a player and win it; buy one with Buy Now. Coins go down by the
      right amount, and the player arrives in New Items.
- [ ] List a player on the Transfer List. It appears there; pressing on it
      does something.
- [ ] Search for and buy staff, consumables and club items.

## 3. Store and packs

- [ ] Open a few packs. Duplicates are marked; moving one to your club is
      refused.
- [ ] A Gold or Premium Gold pack sometimes holds a special card
      (needs `specials.txt`, which is there).
- [ ] The "updating catalogue" message doesn't hang.

## 4. Club and squad

- [ ] Use a training card, a position card (e.g. CM to CAM) and a formation
      card.
- [ ] Use contract, fitness and healing cards on a player; the numbers go up
      by about the expected amount, more with staff owned.
- [ ] Make a different ball, kit, badge and stadium active, then switch back.
- [ ] Club search filters (position, nation, league) apply, highest rated
      first.

## 5. Matches

- [ ] Play a match to the end: coins paid, win/draw/loss counted, one
      contract used per starter, fitness down.
- [ ] Team of the Week challenge: the "OfficialK8 TOTW" club can be played,
      and winning pays a prize.
- [ ] One single-player Seasons match and one cup match.

## Known and not expected to work yet

- Scroll sound on the pause menu (issue #13).
- Input stopping after deleting the club (issue #12).
- Leaderboards, trophy art and the tutorials are left unserved on purpose.

## After testing

Close the game and tell Claude what you saw. The logs are in
`%APPDATA%\FUT13Enhanced\logs\`; Claude reads them before anything else.
