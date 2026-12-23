// Game rules only: no UnityEngine here, so they can be tested with plain .NET.
using System;
using System.Collections.Generic;

namespace TurboCursa
{
    public struct Controls
    {
        public bool Left, Right, Up, Down, Turbo;
    }

    public enum Screen { Ready, Run, Paused, Over }

    public enum Kind { Barrier, Line, Van, Shell, Ramp, Magnet, Shield, Double }

    public class Thing
    {
        public float Z;
        public int Lane;
        public Kind Kind;
        public bool Gone;
    }

    /// <summary>Faleza: endless courier on three lanes.</summary>
    public partial class Runner
    {
        public const float JumpT = 0.72f, SlideT = 0.70f, RampT = 3f, PowerT = 8f, DayM = 1800f;
        const float View = 160f;
        public Screen Screen = Screen.Ready;
        public readonly List<Thing> Things = new List<Thing>();
        public float Dist, X, JumpLeft, SlideLeft, RampLeft, MagnetLeft, DoubleLeft, OverTime;
        public int Lane, Shells, Best, Jumps, Ducks;
        public const int TopN = 5, MaxRank = 10, Outfits = 4;
        public static readonly int[] Unlock = { 0, 100, 400, 1000 };
        public int Rank, Bank, Outfit;
        public readonly int[] Top = new int[TopN];
        public readonly bool[] Done = new bool[3];
        public bool Shield;
        float score, safe, nextZ;
        Controls prev;
        Random rng;
        readonly int seed;

        public Runner(int seed) { this.seed = seed; rng = new Random(seed); }

        public int Score => (int)score;
        public float Speed => Math.Min(38f, 16f + Dist * 0.012f);
        public int Points => (1 + Rank + Math.Min(Shells / 25, 5)) * (DoubleLeft > 0 ? 2 : 1);
        /// <summary>0 at sunset, 1 at midnight, back to 0 at dawn.</summary>
        public float Night { get { float t = Dist / DayM % 1f; return 1f - Math.Abs(2f * t - 1f); } }

        public void Start()
        {
            Screen = Screen.Run;
            rng = new Random(seed);
            Things.Clear();
            Dist = X = JumpLeft = SlideLeft = RampLeft = MagnetLeft = DoubleLeft = OverTime = 0;
            Lane = Shells = Jumps = Ducks = 0;
            Array.Clear(Done, 0, 3);
            score = safe = 0;
            Shield = false;
            nextZ = 30f;
            Spawn();
        }

        public void TogglePause()
        {
            if (Screen == Screen.Run) Screen = Screen.Paused;
            else if (Screen == Screen.Paused) Screen = Screen.Run;
        }

        void Add(float z, int lane, Kind k) => Things.Add(new Thing { Z = z, Lane = lane, Kind = k });

        // one lane of every row is always free
        void Spawn()
        {
            while (nextZ < Dist + View)
            {
                float z = nextZ;
                int free = rng.Next(3) - 1;
                bool ramp = z > 120f && rng.Next(14) == 0;
                if (!ramp && z > 60f && rng.Next(11) == 0) Add(z + 6f, free, (Kind)((int)Kind.Magnet + rng.Next(3)));
                for (int lane = -1; lane <= 1; lane++)
                {
                    if (lane == free)
                    {
                        if (ramp) Add(z, lane, Kind.Ramp);
                        else for (int i = 0; i < 4; i++) Add(z - 3f + i * 2f, lane, Kind.Shell);
                    }
                    else if (rng.Next(10) < 7) Add(z, lane, (Kind)rng.Next(3));
                }
                nextZ += Speed * 0.95f + rng.Next(6);
            }
        }

        public void Update(float dt, Controls c)
        {
            dt = Math.Max(0f, Math.Min(dt, 0.05f));
            bool left = c.Left && !prev.Left, right = c.Right && !prev.Right;
            bool up = c.Up && !prev.Up, down = c.Down && !prev.Down;
            prev = c;
            if (Screen == Screen.Over) OverTime += dt;
            if (Screen != Screen.Run) return;
            if (left) Lane = Math.Max(Lane - 1, -1);
            if (right) Lane = Math.Min(Lane + 1, 1);
            if (up && JumpLeft <= 0 && RampLeft <= 0) { JumpLeft = JumpT; SlideLeft = 0; Jumps++; }
            if (down && RampLeft <= 0) { JumpLeft = 0; SlideLeft = SlideT; Ducks++; }
            JumpLeft = Math.Max(0, JumpLeft - dt);
            SlideLeft = Math.Max(0, SlideLeft - dt);
            RampLeft = Math.Max(0, RampLeft - dt);
            MagnetLeft = Math.Max(0, MagnetLeft - dt);
            DoubleLeft = Math.Max(0, DoubleLeft - dt);
            safe = Math.Max(0, safe - dt);
            X += (Lane - X) * Math.Min(1f, dt * 14f);

            float old = Dist;
            Dist += Speed * dt;
            score += (Dist - old) * Points;
            Spawn();

            bool hit = false;
            foreach (var t in Things)
            {
                bool pulled = MagnetLeft > 0 && t.Kind == Kind.Shell;
                if (t.Gone || (t.Lane != Lane && !pulled) || t.Z <= old || t.Z > Dist) continue;
                bool high = RampLeft > 0;
                switch (t.Kind)
                {
                    case Kind.Shell: Shells++; score += 2 * Points; t.Gone = true; break;
                    case Kind.Ramp: RampLeft = RampT; break;
                    case Kind.Magnet: MagnetLeft = PowerT; t.Gone = true; break;
                    case Kind.Shield: Shield = true; t.Gone = true; break;
                    case Kind.Double: DoubleLeft = PowerT; t.Gone = true; break;
                    case Kind.Barrier: hit |= !high && JumpLeft <= 0; break;
                    case Kind.Line: hit |= !high && SlideLeft <= 0; break;
                    case Kind.Van: hit |= !high; break;
                }
            }
            Things.RemoveAll(t => t.Gone || t.Z < Dist - 12f);

            for (int i = 0; i < 3; i++) if (Progress(i) >= Goal(i)) Done[i] = true;

            if (hit && safe <= 0)
            {
                if (Shield) { Shield = false; safe = 1f; }
                else Finish();
            }
        }
    }

    public partial class Runner
    {
        /// <summary>0 shells, 1 metres, 2 points, 3 jumps, 4 ducks.</summary>
        public int MissionKind(int i) => i < 2 ? i : 2 + Rank % 3;

        public int Goal(int i)
        {
            switch (MissionKind(i))
            {
                case 0: return 25 + 10 * Rank;
                case 1: return 300 + 150 * Rank;
                case 2: return 500 + 400 * Rank;
                case 3: return 5 + Rank;
                default: return 4 + Rank;
            }
        }

        public int Progress(int i)
        {
            switch (MissionKind(i))
            {
                case 0: return Shells;
                case 1: return (int)Dist;
                case 2: return Score;
                case 3: return Jumps;
                default: return Ducks;
            }
        }

        public void NextOutfit()
        {
            do Outfit = (Outfit + 1) % Outfits; while (Bank < Unlock[Outfit]);
        }

        void Finish()
        {
            Screen = Screen.Over;
            OverTime = 0;
            Best = Math.Max(Best, Score);
            Top[TopN - 1] = Math.Max(Top[TopN - 1], Score);
            Array.Sort(Top);
            Array.Reverse(Top);
            Bank += Shells;
            if (Done[0] && Done[1] && Done[2] && Rank < MaxRank) Rank++;
        }

        public string Save() => string.Join(";", new[] { "FZ1", Best.ToString(), Bank.ToString(), Rank.ToString(), Outfit.ToString(), string.Join(",", Top) });

        /// <summary>Refuses text it does not understand and clamps the numbers.</summary>
        public bool Load(string text)
        {
            var p = (text ?? "").Split(';');
            if (p.Length != 6 || p[0] != "FZ1") return false;
            if (!int.TryParse(p[1], out int best) || !int.TryParse(p[2], out int bank) || !int.TryParse(p[3], out int rank) || !int.TryParse(p[4], out int outfit)) return false;
            Best = Math.Max(0, best); Bank = Math.Max(0, bank);
            Rank = Math.Max(0, Math.Min(MaxRank, rank));
            Outfit = Math.Max(0, Math.Min(Outfits - 1, outfit));
            if (Bank < Unlock[Outfit]) Outfit = 0;
            var t = p[5].Split(',');
            for (int i = 0; i < TopN; i++) Top[i] = i < t.Length && int.TryParse(t[i], out int v) ? Math.Max(0, v) : 0;
            return true;
        }
    }
}
