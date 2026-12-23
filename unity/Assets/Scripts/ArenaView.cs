using System.Collections.Generic;
using UnityEngine;

namespace TurboCursa
{
    public class ArenaView
    {
        public readonly Arena Game;
        public readonly Camera Cam;
        readonly Transform root;
        readonly bool shared;
        readonly List<Transform> players = new List<Transform>(), food = new List<Transform>();

        public ArenaView(int humans, int seed)
        {
            shared = humans == 2;
            Game = new Arena(humans);
            Game.Start(seed);
            root = Gfx.Group("Arena", null);
            Cam = Gfx.NewCamera(root, new Rect(0, 0, 1, 1));
            float s = Arena.Size;
            Gfx.Box(root, 0, -0.6f, 0, s * 2 + 4, 1f, s * 2 + 4, Gfx.Mat(0x141c30, 0.85f, 0.3f));
            for (float v = -s; v <= s; v += 8f)
            {
                Gfx.Box(root, v, -0.08f, 0, 0.12f, 0.02f, s * 2, Gfx.Mat(0x2a6a9a, 0.5f, 0, 1f));
                Gfx.Box(root, 0, -0.08f, v, s * 2, 0.02f, 0.12f, Gfx.Mat(0x2a6a9a, 0.5f, 0, 1f));
            }
            foreach (float e in new[] { -s - 1.5f, s + 1.5f })
            {
                Gfx.Box(root, e, 0.5f, 0, 0.6f, 1.2f, s * 2 + 4, Gfx.Mat(0xc73a8a, 0.6f, 0.2f, 2f));
                Gfx.Box(root, 0, 0.5f, e, s * 2 + 4, 1.2f, 0.6f, Gfx.Mat(0xc73a8a, 0.6f, 0.2f, 2f));
            }
            int[] colours = { 0xd7263d, 0x1fa6a0, 0x7b5cd6, 0xffc83d, 0x3fa34d, 0xe8682c };
            for (int i = 0; i < Game.Players.Count; i++)
            {
                var p = Gfx.Group("Vortex", root);
                Gfx.Ball(p, 0, 0, 0, 2f, Gfx.Mat(colours[i], 0.95f, 0.6f, 0.4f));
                for (int k = 0; k < 10; k++)
                {
                    float a = k * Mathf.PI / 5;
                    Gfx.Ball(p, Mathf.Cos(a) * 1.5f, -0.5f, Mathf.Sin(a) * 1.5f, 0.15f + k * 0.03f, Gfx.Mat(colours[i], 0.8f, 0, 3f));
                }
                players.Add(p);
            }
            int[] bits = { 0x40e0ff, 0xff70a0, 0xa0ff60, 0xffe060 };
            for (int i = 0; i < Game.Food.Count; i++) food.Add(Gfx.Ball(root, 0, 0, 0, 1f, Gfx.Mat(bits[i % 4], 0.8f, 0.2f, 1.5f)));
        }

        public void Tick(float dt, Controls one, Controls two)
        {
            Game.Update(dt, one, two);
            for (int i = 0; i < players.Count; i++)
            {
                var b = Game.Players[i];
                players[i].gameObject.SetActive(!b.Gone);
                players[i].localPosition = new Vector3(b.X, b.R * 0.9f, b.Z);
                players[i].localScale = Vector3.one * b.R;
                players[i].localRotation = Quaternion.Euler(0, Time.time * (260f - b.R * 20f), 0);
            }
            for (int i = 0; i < food.Count; i++)
            {
                var b = Game.Food[i];
                food[i].localPosition = new Vector3(b.X, b.R, b.Z);
                food[i].localScale = Vector3.one * b.R * 2;
            }
            var one0 = Game.Players[0];
            var centre = new Vector3(one0.X, 0, one0.Z);
            float zoom = 1f + one0.R * 0.18f;
            // two players share a view high enough for both
            if (shared)
            {
                var other = Game.Players[1];
                var q = new Vector3(other.X, 0, other.Z);
                zoom = 1f + Mathf.Max(one0.R, other.R) * 0.12f + Vector3.Distance(centre, q) / 30f;
                centre = (centre + q) / 2;
            }
            var want = centre + new Vector3(0, 24f, -17f) * zoom;
            Cam.transform.localPosition = Vector3.Lerp(Cam.transform.localPosition, want, 1 - Mathf.Exp(-6 * dt));
            Cam.transform.localRotation = Quaternion.Euler(55, 0, 0);
        }

        public void Destroy() => Object.Destroy(root.gameObject);
    }
}
