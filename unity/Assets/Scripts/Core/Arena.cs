using System;
using System.Collections.Generic;

namespace TurboCursa
{
    public class Ball
    {
        public float X, Z, R, Vx, Vz;
        public bool Gone;
    }

    /// <summary>Vortex arena: swallow what is smaller than you, be the biggest after 90 s.</summary>
    public class Arena
    {
        public const float Size = 40f, Length = 90f;
        public Screen Screen = Screen.Ready;
        public float Left;
        public readonly List<Ball> Players = new List<Ball>();
        public readonly List<Ball> Food = new List<Ball>();
        Random rng = new Random(1);
        readonly int humans;

        public Arena(int humans) { this.humans = humans; }

        float Spot() => (float)(rng.NextDouble() * 2 - 1) * (Size - 2f);

        public void Start(int seed)
        {
            rng = new Random(seed);
            Screen = Screen.Run;
            Left = Length;
            Players.Clear();
            Food.Clear();
            for (int i = 0; i < 6; i++)
            {
                double a = i * Math.PI / 3;
                Players.Add(new Ball { X = (float)Math.Cos(a) * 25f, Z = (float)Math.Sin(a) * 25f, R = 1.2f });
            }
            for (int i = 0; i < 220; i++) Food.Add(new Ball { X = Spot(), Z = Spot(), R = 0.3f + (float)rng.NextDouble() * 0.7f });
        }

        public void TogglePause()
        {
            if (Screen == Screen.Run) Screen = Screen.Paused;
            else if (Screen == Screen.Paused) Screen = Screen.Run;
        }

        static float Far(Ball a, Ball b) => (float)Math.Sqrt((a.X - b.X) * (a.X - b.X) + (a.Z - b.Z) * (a.Z - b.Z));

        /// <summary>Screen Up is +z.</summary>
        public void Update(float dt, Controls one, Controls two)
        {
            dt = Math.Max(0f, Math.Min(dt, 0.05f));
            if (Screen != Screen.Run) return;
            Left -= dt;
            for (int i = 0; i < Players.Count; i++)
            {
                var p = Players[i];
                if (p.Gone) continue;
                float dx = 0, dz = 0;
                if (i < humans)
                {
                    var c = i == 0 ? one : two;
                    dx = (c.Right ? 1 : 0) - (c.Left ? 1 : 0);
                    dz = (c.Up ? 1 : 0) - (c.Down ? 1 : 0);
                }
                else
                {
                    Ball best = null;
                    float d = float.MaxValue;
                    foreach (var f in Food) if (!f.Gone && f.R < p.R * 0.85f && Far(p, f) < d) { d = Far(p, f); best = f; }
                    if (best != null) { dx = best.X - p.X; dz = best.Z - p.Z; }
                }
                float len = (float)Math.Sqrt(dx * dx + dz * dz);
                float speed = i < humans ? 12f - p.R * 0.6f : 9f - p.R * 0.6f;
                speed = Math.Max(4f, speed);
                if (len > 0) { dx /= len; dz /= len; }
                p.Vx += (dx * speed - p.Vx) * Math.Min(1f, dt * 6f);
                p.Vz += (dz * speed - p.Vz) * Math.Min(1f, dt * 6f);
                p.X = Math.Max(-Size, Math.Min(Size, p.X + p.Vx * dt));
                p.Z = Math.Max(-Size, Math.Min(Size, p.Z + p.Vz * dt));

                foreach (var f in Food) Swallow(p, f, dt);
                for (int j = 0; j < Players.Count; j++) if (j != i) Swallow(p, Players[j], dt);
            }
            foreach (var f in Food)
                if (f.Gone) { f.Gone = false; f.X = Spot(); f.Z = Spot(); f.R = 0.3f + (float)rng.NextDouble() * 0.7f; }
            if (Left <= 0 || Players[0].Gone) Screen = Screen.Over;
        }

        void Swallow(Ball p, Ball f, float dt)
        {
            if (f.Gone || f.R > p.R * 0.85f) return;
            float d = Far(p, f);
            if (d > p.R * 2.2f) return;
            if (d < p.R)
            {
                f.Gone = true;
                p.R = Math.Min(9f, (float)Math.Pow(p.R * p.R * p.R + f.R * f.R * f.R * 0.6f, 1.0 / 3));
                return;
            }
            f.X += (p.X - f.X) / d * dt * 6f;
            f.Z += (p.Z - f.Z) / d * dt * 6f;
        }

        public int Rank(int who)
        {
            int r = 1;
            foreach (var p in Players) if (!p.Gone && p.R > Players[who].R) r++;
            return r;
        }
    }
}
