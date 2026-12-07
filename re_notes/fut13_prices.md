# FUT 13 market prices

What the server's prices (`server/blaze/src/market.rs`, `value` and
`item_value`) are based on. Gathered 2026-12-05.

## Sources

Fan guides from October 2012 to March 2013. Their figures are mostly the
authors' estimates, not recorded sales.

- <https://fifauteam.com/expensive-fifa-13-ultimate-team-players/> (Dec 2012)
- <https://fifauteam.com/expensive-fifa-13-ultimate-team-cards/> (Dec 2012)
- <https://fifauteam.com/fut-13-barclays-premier-league-squad/> and the Liga
  BBVA guide (<https://fifauteam.com/?p=1669>), Oct 2012
- <https://fifauteam.com/fifa-13-ultimate-team-brazilian-squad/> (Mar 2013,
  "averages for February")
- <https://www.givemesport.com/88059272-doumbia-ibarbo-emenike-fifas-50-most-overpowered-players-of-all-time-ranked/>
  (a later look back: which cards were thought overpowered, no prices)

## Anchor prices (coins)

| Card | Guide |
|---|---|
| Ronaldo 92 | 900k-1,400k |
| Messi 94 | 700k-1,100k |
| Ribery 90, Ibrahimovic 88 | 450k-650k |
| Robben 88 | 200k-350k |
| Dani Alves 84 | 150k-220k |
| Thiago Silva 87 | 150k-200k |
| Neymar 85 | 155k |
| Rooney 89 | 140k-180k |
| Agbonlahor 74 (silver) | 130k-180k |
| Vidic 89 | 120k-170k |
| Marcelo 83 | 50k |
| Hulk 84, Robinho 83 | 12k-13k |
| Ramires 81, Pato 83, Lucas 82 | 8k-10k |
| Squad fillers 80-84 | 1k-6k |
| CAM to CM card | 6k-10k |
| CF to ST card, 4-1-2-1-2 card | 4k-8k |
| Rare silver head coaches | 3k-7k |
| Low, del Bosque (managers) | 2k-3k |

## The model

A price by rating, multiplied by pace (by position; far more for silvers),
league (England, then Spain), being Brazilian, strength for forwards and
dribbling. Traits count for less from 85 up. Eleven players whose guide price
the numbers cannot explain carry their own multiplier (`DEMAND`).

## Not backed by a source

Reus (raised on the user's memory of him), most silvers other than
Agbonlahor, bronzes, special cards' multipliers, contracts, fitness, healing,
training boosts, club items, and every position or formation card not in the
table.

## Learning from trades (`server/blaze/src/learn.rs`)

An online model on top of the researched price: the price is multiplied by
`exp(sum of weights)`, clamped to half and double. The weights are the card's
own, its base player's (for a special), and shared ones for league, nation,
rating, line and tier, and pace band (for non-players, the item kind). Each
real trade gives a target move in log terms, and each weight steps towards it
(0.15 for the card, 0.02 for each shared trait):

| Trade | Move |
|---|---|
| Bought at P (Buy Now or a won auction) | `ln(P / market price)` kept to 0..0.5, plus 0.03 |
| Own card sold at P | `ln(P / market price)` kept to -0.5..0.5 |
| Own listing ended unsold (relisted or taken back) | -0.04 |

Changes count from the next market hour, and each hour's version is kept for
three days, so a listing keeps one price for its whole life. Weights halve
after a week with no new trades. The simulated buyers and sellers price from
the model, so their trades are not fed back. AI Players and other players, once they
exist, would report trades the same way (`learn::observe`).

