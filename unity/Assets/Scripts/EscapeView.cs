using UnityEngine;

namespace TurboCursa
{
    public class EscapeView
    {
        public readonly Escape Game;
        public readonly Camera Cam;
        readonly Transform root;
        readonly Transform[] men = new Transform[2], bars = new Transform[2];

        public EscapeView(bool bot, int seed)
        {
            Game = new Escape(bot);
            Game.Start(seed);
            root = Gfx.Group("Escape", null);
            Cam = Gfx.NewCamera(root, new Rect(0, 0, 1, 1));
            int[] walls = { 0x6a5a78, 0x8a5a50, 0x4a6478, 0x7a6a4a };
            int n = 0;
            foreach (var r in Game.Roofs)
            {
                float w = r.To - r.From, mid = (r.From + r.To) / 2;
                Gfx.Box(root, mid, r.Height - 8f, 0, w, 16f, 5f, Gfx.Mat(walls[n % 4], 0.2f));
                Gfx.Box(root, mid, r.Height - 0.1f, 0, w + 0.3f, 0.25f, 5.4f, Gfx.Mat(0x2a2a34, 0.5f, 0.2f));
                for (float x = r.From + 1f; x < r.To - 0.8f; x += 1.8f)
                    for (float y = r.Height - 2f; y > r.Height - 10f; y -= 2.2f)
                        Gfx.Box(root, x, y, -2.53f, 0.9f, 1.2f, 0.08f, (int)(x * 7 + y * 3) % 3 == 0 ? Gfx.Mat(0xffd27a, 0.5f, 0, 1f) : Gfx.Mat(0x141c30, 0.95f, 0.7f));
                if (n % 2 == 1) Gfx.Box(root, mid, r.Height + 0.6f, 1.8f, 1.4f, 1.2f, 1f, Gfx.Mat(0x9a9aa8, 0.6f, 0.7f));
                // towers far behind
                Gfx.Box(root, mid + 3f, -6f + n * 5 % 9, 26f + n % 3 * 8, 6f, 24f, 5f, Gfx.Mat(0x2a2850, 0.3f));
                n++;
            }
            // the way out
            var last = Game.Roofs[Game.Roofs.Count - 1];
            Gfx.Box(root, Game.Exit + 1f, last.Height + 2f, 1.5f, 0.25f, 4f, 0.25f, Gfx.Mat(0xd0d4dc, 0.8f, 0.9f));
            Gfx.Box(root, Game.Exit + 1.9f, last.Height + 3.4f, 1.5f, 1.6f, 1f, 0.1f, Gfx.Mat(0x40e0a0, 0.5f, 0, 3f));
            for (int i = 0; i < 2; i++)
            {
                var man = Gfx.Group("Runner", root);
                int c = i == 0 ? 0xd7263d : 0x1fa6a0;
                Gfx.Shape(PrimitiveType.Capsule, man, new Vector3(0, 0.8f, 0), new Vector3(0.7f, 0.6f, 0.7f), Gfx.Mat(c, 0.4f));
                Gfx.Ball(man, 0, 1.6f, 0, 0.6f, Gfx.Mat(0xe0ac7e));
                Gfx.Ball(man, 0, 1.78f, 0, 0.62f, Gfx.Mat(c, 0.8f, 0.1f));
                foreach (float x in new[] { -0.2f, 0.2f }) Gfx.Box(man, x, 0.15f, 0, 0.22f, 0.4f, 0.3f, Gfx.Mat(0x20242c));
                men[i] = man;
                bars[i] = Gfx.Box(root, 0, 0, 0, 1f, 0.16f, 0.1f, Gfx.Mat(0xffd030, 0.5f, 0, 3f));
            }
        }

        public void Tick(float dt, Controls one, Controls two)
        {
            Game.Update(dt, one, two);
            for (int i = 0; i < 2; i++)
            {
                var p = Game.Players[i];
                float z = i == 0 ? -0.9f : 0.9f;
                men[i].localPosition = new Vector3(p.X, p.Y, z);
                men[i].localRotation = Quaternion.Euler(0, 0, p.Grounded ? -p.Aim * p.Charge * 22f : -p.Vx * 3f);
                men[i].localScale = new Vector3(1, 1 - p.Charge * 0.35f, 1);
                bars[i].gameObject.SetActive(p.Charge > 0);
                bars[i].localPosition = new Vector3(p.X, p.Y + 2.3f + i * 0.25f, z);
                bars[i].localScale = new Vector3(2f * p.Charge / Escape.FullCharge, 0.16f, 0.1f);
            }
            var a = Game.Players[0];
            var b = Game.Players[1];
            float spread = Mathf.Clamp(Mathf.Abs(a.X - b.X), 0, 24);
            var want = new Vector3((a.X + b.X) / 2 + 2f, Mathf.Max(a.Y, b.Y, -4f) + 3f, -10.5f - spread * 0.75f);
            Cam.transform.localPosition = Vector3.Lerp(Cam.transform.localPosition, want, 1 - Mathf.Exp(-5 * dt));
            Cam.transform.localRotation = Quaternion.Euler(10, 0, 0);
        }

        public void Destroy() => Object.Destroy(root.gameObject);
    }
}
