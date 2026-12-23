using System;
using System.Collections.Generic;

namespace TurboCursa
{
    public class Jumper
    {
        public float X, Y, Vx, Vy, Back, Charge;
        public int Aim;
        public bool Grounded;
    }

    public struct Roof
    {
        public float From, To, Height;
    }

    /// <summary>Rooftop getaway for two: hold left or right to wind up a hop, let go to jump.</summary>
    public class Escape
    {
        public Screen Screen = Screen.Ready;
        public readonly List<Roof> Roofs = new List<Roof>();
        public readonly Jumper[] Players = { new Jumper(), new Jumper() };
        public int Winner = -1;
        public float Exit, Time;
        readonly bool bot;
        float think;

        public Escape(bool bot) { this.bot = bot; }

        public void Start(int seed)
        {
            var rng = new Random(seed);
            Screen = Screen.Run;
            Winner = -1;
            Time = think = 0;
            Roofs.Clear();
            float x = -4f, h = 0;
            for (int i = 0; i < 18; i++)
            {
                float w = 7f + rng.Next(5);
                Roofs.Add(new Roof { From = x, To = x + w, Height = h });
                x += w + 1.5f + (float)rng.NextDouble() * 1.5f;
                h = Math.Max(-3f, Math.Min(4f, h + rng.Next(3) - 1));
            }
            Exit = Roofs[Roofs.Count - 1].From + 3f;
            for (int i = 0; i < 2; i++)
            {
                var p = Players[i];
                p.X = i * 1.5f; p.Y = 0; p.Vx = p.Vy = p.Back = p.Charge = 0; p.Aim = 0; p.Grounded = true;
            }
        }

        public void TogglePause()
        {
            if (Screen == Screen.Run) Screen = Screen.Paused;
            else if (Screen == Screen.Paused) Screen = Screen.Run;
        }

        Roof? Under(float x)
        {
            foreach (var r in Roofs) if (x >= r.From && x <= r.To) return r;
            return null;
        }

        public const float FullCharge = 0.8f;

        static void Hop(Jumper p, int dir, float power)
        {
            if (!p.Grounded) return;
            p.Vx = dir * (2.5f + 6f * power);
            p.Vy = 9f + 3f * power;
            p.Grounded = false;
        }

        public void Update(float dt, Controls one, Controls two)
        {
            dt = Math.Max(0f, Math.Min(dt, 0.05f));
            if (Screen != Screen.Run) return;
            Time += dt;
            for (int i = 0; i < 2; i++)
            {
                var p = Players[i];
                var c = i == 0 ? one : two;
                if (i == 1 && bot) Bot(p, dt);
                else if (p.Grounded)
                {
                    int dir = c.Left ? -1 : c.Right ? 1 : 0;
                    if (dir != 0) { p.Aim = dir; p.Charge = Math.Min(FullCharge, p.Charge + dt); }
                    else if (p.Aim != 0) { Hop(p, p.Aim, p.Charge / FullCharge); p.Aim = 0; p.Charge = 0; }
                }
                Move(p, dt);
                if (p.Grounded && p.X >= Exit && Winner < 0) { Winner = i; Screen = Screen.Over; }
            }
        }

        void Move(Jumper p, float dt)
        {
            if (p.Grounded) return;
            p.Vy -= 24f * dt;
            float nx = p.X + p.Vx * dt, ny = p.Y + p.Vy * dt;
            var r = Under(nx);
            if (r.HasValue && p.Vy <= 0 && p.Y >= r.Value.Height - 0.05f && ny <= r.Value.Height)
            {
                p.X = nx; p.Y = r.Value.Height; p.Vx = p.Vy = 0; p.Grounded = true; p.Back = p.X;
                return;
            }
            // a wall: the side of a taller building
            if (r.HasValue && ny < r.Value.Height - 0.05f && p.Y < r.Value.Height) p.Vx = 0;
            else p.X = nx;
            p.Y = ny;
            if (p.Y < -12f)
            {
                var safe = Under(p.Back) ?? Roofs[0];
                p.X = safe.From + 1f; p.Y = safe.Height; p.Vx = p.Vy = 0; p.Grounded = true;
            }
        }

        /// <summary>Where a hop of this strength would end; null when it falls.</summary>
        float? Landing(Jumper p, float power)
        {
            var ghost = new Jumper { X = p.X, Y = p.Y, Back = p.Back, Grounded = true };
            Hop(ghost, 1, power);
            for (int i = 0; i < 240; i++)
            {
                Move(ghost, 1f / 60);
                if (ghost.Grounded) return ghost.Y <= -12f || ghost.X <= p.X ? (float?)null : ghost.X;
                if (ghost.Y < -11.5f) return null;
            }
            return null;
        }

        void Bot(Jumper p, float dt)
        {
            think -= dt;
            if (think > 0 || !p.Grounded) return;
            think = 0.45f;
            float best = -1, x = p.X;
            for (int i = 0; i <= 10; i++)
            {
                var to = Landing(p, i / 10f);
                if (to.HasValue && to.Value > x) { x = to.Value; best = i / 10f; }
            }
            if (best >= 0) Hop(p, 1, best);
            else Hop(p, -1, 0.2f);
        }
    }
}
