using System;
using TurboCursa;

static class Tests
{
    static void Check(bool ok, string what) { if (!ok) { Console.WriteLine("FAIL " + what); Environment.Exit(1); } Console.WriteLine("ok " + what); }

    static void Play(Race r, int seconds)
    {
        bool press = false;
        for (int i = 0; i < 60 * seconds && r.Screen == Screen.Run; i++)
        {
            press = !press;
            float aim = r.Thief != null ? r.Thief.X : 0f;
            foreach (var p in r.Items) if (p.Dist > r.Dist) { aim = p.X; break; }
            if (r.Mode == RaceMode.Rush)
            {
                aim = r.X;
                float best = -1;
                foreach (var lane in new[] { -0.55f, 0f, 0.55f })
                {
                    float free = 999;
                    foreach (var o in r.Others) if (Math.Abs(o.X - lane) < 0.3f && o.Dist > r.Dist - 3 && o.Dist - r.Dist < free) free = o.Dist - r.Dist;
                    free -= Math.Abs(lane - r.X) * 20;
                    if (free > best) { best = free; aim = lane; }
                }
            }
            bool left = r.X > aim + 0.05f, right = r.X < aim - 0.05f;
            if (r.Flipped) { var t = left; left = right; right = t; }
            r.Update(1f / 60, new Controls { Up = true, Turbo = press, Left = left, Right = right });
        }
    }

    static void Main()
    {
        var idle = new Runner(1); idle.Start();
        for (int i = 0; i < 2000 && idle.Screen == Screen.Run; i++) idle.Update(1f / 60, default);
        Check(idle.Screen == Screen.Over && idle.Top[0] == idle.Best && idle.Best > 0, "runner ends and records the score");
        var copy = new Runner(2);
        Check(copy.Load(idle.Save()) && copy.Best == idle.Best && !copy.Load("junk") && !copy.Load("FZ1;a;b;c;d;e"), "save text round trip, junk refused");
        copy.Bank = 450; copy.NextOutfit(); copy.NextOutfit(); copy.NextOutfit();
        Check(copy.Outfit == 0, "locked outfits are skipped");

        for (int seed = 0; seed < 20; seed++)
        {
            var b = new Runner(seed); b.Start();
            bool flip = false;
            for (int i = 0; i < 60 * 90 && b.Screen == Screen.Run; i++)
            {
                float z = float.MaxValue;
                foreach (var t in b.Things) if (t.Kind <= Kind.Van && t.Z > b.Dist && t.Z < z) z = t.Z;
                int free = b.Lane;
                for (int l = -1; l <= 1; l++)
                    if (!b.Things.Exists(t => t.Kind <= Kind.Van && t.Lane == l && t.Z == z) && b.Things.Exists(t => t.Kind <= Kind.Van && t.Lane == free && t.Z == z)) free = l;
                flip = !flip;
                b.Update(1f / 60, new Controls { Left = flip && free < b.Lane, Right = flip && free > b.Lane });
            }
            if (b.Screen != Screen.Run) Check(false, "runner seed " + seed + " passable");
        }
        Check(true, "20 runner seeds stay passable for 90 s");

        foreach (RaceMode m in Enum.GetValues(typeof(RaceMode)))
        {
            var r = new Race(m, 3); r.Start();
            Play(r, 900);
            bool endless = m == RaceMode.Zen;
            Check(endless ? r.Screen == Screen.Run && r.Dist > 1000 : r.Screen == Screen.Over,
                $"{m}: {(r.Screen == Screen.Over ? (r.Won ? "won" : "lost") : "running")}, {(int)r.Dist} m, {r.Time:0} s, score {r.Score}, hits {r.Hits}");
            var s = new Race(m, 3); s.Start();
            for (int i = 0; i < 60 * 100; i++) s.Update(1f / 60, default);
            if (s.Timed && (s.Screen != Screen.Over || s.Won)) Check(false, m + ": doing nothing must lose");
        }

        var a = new Arena(1); a.Start(5);
        for (int i = 0; i < 60 * 100 && a.Screen == Screen.Run; i++) a.Update(1f / 60, default, default);
        Check(a.Screen == Screen.Over, "arena ends; an idle player ranks " + a.Rank(0));

        int finished = 0;
        for (int seed = 0; seed < 20; seed++)
        {
            var e = new Escape(true); e.Start(seed);
            for (int i = 0; i < 60 * 180 && e.Screen == Screen.Run; i++) e.Update(1f / 60, default, default);
            if (e.Winner == 1) finished++;
        }
        Check(finished == 20, "the escape bot reaches the exit on " + finished + " of 20 roof lines");
        Check(TurboCursa.Text.Table.Length == 43 && Array.TrueForAll(TurboCursa.Text.Table, r => r.Length == 8 && Array.TrueForAll(r, c => c.Length > 0)),
            "43 texts in 8 languages");
    }
}
