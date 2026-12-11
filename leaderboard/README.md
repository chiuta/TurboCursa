# Leaderboard

Add a run file to `runs/` through a pull request. A run file is two lines:

```
TCR1;…the run code printed by --record…
Your Name
```

Record with `turbo --showcase 3 --record run.tcr`, then append your name on a second line.
CI replays every file with the game itself (`turbo --board leaderboard/runs`): a run that does not
finish is rejected, and the table in `../LEADERBOARD.md` shows only replayed times.

**Relay by letter:** `turbo --letter run.tcr --name You > letter.txt` turns a run into a challenge;
send the text to a friend. They open it with `turbo --letter letter.txt`, drive the same stage with
`--record`, and answer with `turbo --letter letter.txt --answer theirs.tcr`, which says who won
and by how much.
