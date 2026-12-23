using System;
using System.Collections.Generic;

namespace TurboCursa
{
    public enum RaceMode { Campaign, TimeTrial, Endless, Rush, Collector, Slalom, Mirror, Blackout, Zen, Versus, Daily, Chase, Sunrise }

    public class Rival
    {
        public float Dist, X, Speed, Target;
        public bool Ahead;
    }

    public class Pickup
    {
        public float Dist, X;
        public bool Gone;
    }

    /// <summary>One road game. The mode decides traffic, clock and goal.</summary>
    public class Race
    {
        public const float Lap = 2400f, MaxSpeed = 72f, TurboSpeed = 96f, Stage = 1800f;
        public const int Stages = 4, Laps = 3;
        public readonly RaceMode Mode;
        public readonly int Seed;
        public Screen Screen = Screen.Ready;
        public float Dist, X, Speed, TurboLeft, Time, Clock, Countdown, Banner, Fuel, Gap;
        public int Turbos, Grazes, Score, Combo, Hits;
        public bool Won;
        public readonly List<Rival> Others = new List<Rival>();
        public readonly List<Pickup> Items = new List<Pickup>();
        /// <summary>The car that runs away in Chase.</summary>
        public Rival Thief;
        bool prevTurbo;
        float nextItem, bumped;
        Random rng;

        public Race(RaceMode mode, int seed) { Mode = mode; Seed = seed; rng = new Random(seed); }

        public bool Timed => Mode == RaceMode.Campaign || Mode == RaceMode.Endless || Mode == RaceMode.Rush || Mode == RaceMode.Collector || Mode == RaceMode.Daily || Mode == RaceMode.Chase;
        /// <summary>Length of the race in metres; 0 means no finish line.</summary>
        public float Goal
        {
            get
            {
                switch (Mode)
                {
                    case RaceMode.Campaign:
                    case RaceMode.Daily:
                    case RaceMode.Mirror:
                    case RaceMode.Blackout: return Stage * Stages;
                    case RaceMode.TimeTrial:
                    case RaceMode.Versus: return Lap * Laps;
                    case RaceMode.Slalom: return Lap * 2;
                    default: return 0;
                }
            }
        }
        /// <summary>0 coast, 1 desert, 2 snow, 3 city.</summary>
        public int Land => ((int)(Math.Max(0, Dist) / Stage) + (Mode == RaceMode.Daily ? Math.Abs(Seed) % 4 : 0)) % 4;
        public bool Flipped => Mode == RaceMode.Mirror && (int)(Time / 7f) % 2 == 1;
        public float Night
        {
            get
            {
                if (Mode == RaceMode.Blackout) return 1f;
                if (Mode == RaceMode.Sunrise) return (float)Math.Sin(Math.Min(1f, Time / 180f) * Math.PI);
                return (float)Math.Abs(Math.Sin(Dist / (Stage * Stages) * Math.PI));
            }
        }
        public int Place { get { int p = 1; foreach (var r in Others) if (r.Dist > Dist) p++; return p; } }

        /// <summary>Bend of the road at distance d (1/m).</summary>
        public float Curve(float d)
        {
            double a = d / Lap * 2 * Math.PI, o = Seed % 100;
            return (float)(0.0036 * Math.Sin(a * 3 + o) + 0.0022 * Math.Sin(a * 7 + 1.3 + o * 2));
        }

        public float Height(float d)
        {
            double a = d / Lap * 2 * Math.PI, o = Seed % 100;
            return (float)(9 * Math.Sin(a * 2 + o) + 3.5 * Math.Sin(a * 9));
        }

        public void Start()
        {
            Screen = Screen.Run;
            rng = new Random(Seed);
            Dist = X = Speed = TurboLeft = Time = Banner = bumped = 0;
            Countdown = 3f;
            Turbos = 3;
            Grazes = Score = Combo = Hits = 0;
            Won = false;
            Fuel = 100f;
            Gap = 120f;
            Clock = Mode == RaceMode.Chase ? 90f : Mode == RaceMode.Rush || Mode == RaceMode.Collector ? 30f : 45f;
            nextItem = 120f;
            Others.Clear();
            Items.Clear();
            Thief = null;
            int count = Mode == RaceMode.TimeTrial || Mode == RaceMode.Zen || Mode == RaceMode.Versus || Mode == RaceMode.Collector || Mode == RaceMode.Slalom ? 0
                : Mode == RaceMode.Rush ? 33 : 11;
            for (int i = 0; i < count; i++)
            {
                float target = (Mode == RaceMode.Rush ? 30f : 58f) + i * (Mode == RaceMode.Rush ? 0.4f : 1.3f) + (float)rng.NextDouble() * 2f;
                Others.Add(new Rival { Dist = 30f + i * (Mode == RaceMode.Rush ? 25f : 7f), X = (i % 3 - 1) * 0.55f, Target = target, Ahead = true });
            }
            if (Mode == RaceMode.Chase)
            {
                Thief = new Rival { Dist = 120f, Target = 62f, Speed = 40f };
                Others.Add(Thief);
            }
        }

        public void TogglePause()
        {
            if (Screen == Screen.Run) Screen = Screen.Paused;
            else if (Screen == Screen.Paused) Screen = Screen.Run;
        }

        void End(bool won) { Screen = Screen.Over; Won = won; }

        public void Update(float dt, Controls c)
        {
            dt = Math.Max(0f, Math.Min(dt, 0.05f));
            bool turbo = c.Turbo && !prevTurbo;
            prevTurbo = c.Turbo;
            if (Screen != Screen.Run) return;
            if (Countdown > 0) { Countdown -= dt; return; }
            Time += dt;
            Banner = Math.Max(0, Banner - dt);
            bumped = Math.Max(0, bumped - dt);
            if (turbo && Turbos > 0 && TurboLeft <= 0) { Turbos--; TurboLeft = 3f; }
            TurboLeft = Math.Max(0, TurboLeft - dt);

            float top = TurboLeft > 0 ? TurboSpeed : MaxSpeed;
            if (Math.Abs(X) > 1f && Mode != RaceMode.Zen) top = Math.Min(top, 30f);
            if (Mode == RaceMode.Sunrise && Fuel <= 0) top = 0;
            float acc = c.Down ? -60f : (c.Up || TurboLeft > 0) && top > 0 ? (TurboLeft > 0 ? 45f : 22f) : -12f;
            Speed += acc * dt;
            if (Speed > top) Speed = Math.Max(top, Speed - 40f * dt);
            Speed = Math.Max(0, Speed);

            float grip = Math.Min(1f, Speed / 20f);
            float steer = (c.Right ? 1f : 0f) - (c.Left ? 1f : 0f);
            if (Flipped) steer = -steer;
            X += steer * 1.7f * grip * dt;
            X -= Curve(Dist) * Speed * Speed * 0.055f * dt;
            float edge = Mode == RaceMode.Zen ? 1f : 1.8f;
            X = Math.Max(-edge, Math.Min(edge, X));
            float old = Dist;
            Dist += Speed * dt;

            Traffic(dt);
            Collect(old);

            if (Goal > 0 && Dist >= Goal) End(Mode != RaceMode.Campaign && Mode != RaceMode.Daily || Place <= 3);
            // checkpoints give time back
            if ((Mode == RaceMode.Campaign || Mode == RaceMode.Daily) && (int)(Dist / (Stage / 2)) > (int)(old / (Stage / 2))) Clock += 16f;
            if (Mode == RaceMode.Endless && (int)(Dist / (Lap / 3)) > (int)(old / (Lap / 3))) Clock += Math.Max(9f, 17f - (int)(Dist / Lap));
            if (Mode == RaceMode.Sunrise)
            {
                Fuel = Math.Max(0, Fuel - dt * (TurboLeft > 0 ? 5f : 2.4f) * (Speed / MaxSpeed + 0.2f));
                if (Time >= 180f) End(true);
                else if (Fuel <= 0 && Speed < 1f) End(false);
            }
            if (Timed && Screen == Screen.Run)
            {
                Clock -= dt;
                if (Clock <= 0) { Clock = 0; End(false); }
            }
            if (Mode != RaceMode.Slalom && Mode != RaceMode.Collector) Score = (int)Dist + Grazes * 100;
        }

        void Traffic(float dt)
        {
            foreach (var r in Others)
            {
                r.Speed = Math.Min(r.Target, r.Speed + 20f * dt);
                if (r == Thief)
                {
                    r.X = (float)Math.Sin(Time * 0.9f) * 0.65f;
                    if (r.Dist - Dist > 250f) r.Speed = 45f;
                }
                r.Dist += r.Speed * dt;
                float gap = r.Dist - Dist, side = Math.Abs(r.X - X);
                if (Math.Abs(gap) < 4.4f && side < 0.32f)
                {
                    if (gap > 0) Speed = Math.Min(Speed, r.Speed * 0.8f);
                    X += X >= r.X ? 0.6f * dt : -0.6f * dt;
                    // five rams stop the thief
                    if (r == Thief && bumped <= 0)
                    {
                        bumped = 1.2f;
                        Banner = 1f;
                        if (++Hits >= 5) End(true);
                    }
                }
                bool ahead = gap > 0;
                if (r != Thief && r.Ahead && !ahead)
                {
                    if (Mode == RaceMode.Rush) Clock += Math.Max(0.2f, 1.2f - Dist / 12000f);
                    if (side >= 0.32f && side < 0.45f)
                    {
                        Banner = 1f;
                        if (++Grazes % 3 == 0) Turbos = Math.Min(5, Turbos + 1);
                    }
                }
                r.Ahead = ahead;
                // endless modes reuse the cars that were left far behind
                if (Goal == 0 && r != Thief && gap < -80f)
                {
                    r.Dist = Dist + 300f + rng.Next(400);
                    r.X = (rng.Next(3) - 1) * 0.55f;
                    r.Ahead = true;
                }
            }
            if (Thief != null) Gap = Thief.Dist - Dist;
        }

        // orbs, rings and fuel cans
        void Collect(float old)
        {
            if (Mode != RaceMode.Collector && Mode != RaceMode.Slalom && Mode != RaceMode.Sunrise) return;
            while (nextItem < Dist + 320f)
            {
                float x = (float)Math.Sin(nextItem * 0.011f) * 0.7f;
                Items.Add(new Pickup { Dist = nextItem, X = x });
                nextItem += Mode == RaceMode.Sunrise ? 420f : Mode == RaceMode.Slalom ? 90f : 30f;
            }
            foreach (var p in Items)
            {
                if (p.Gone || p.Dist <= old || p.Dist > Dist) continue;
                if (Math.Abs(p.X - X) < (Mode == RaceMode.Slalom ? 0.28f : 0.36f))
                {
                    p.Gone = true;
                    if (Mode == RaceMode.Collector) { Score += 10; Clock += Math.Max(0.2f, 0.7f - Dist / 16000f); }
                    else if (Mode == RaceMode.Slalom) Score += 50 * ++Combo;
                    else Fuel = Math.Min(100f, Fuel + 45f);
                }
                else if (Mode == RaceMode.Slalom) Combo = 0;
            }
            Items.RemoveAll(p => p.Gone || p.Dist < Dist - 20f);
        }
    }
}
