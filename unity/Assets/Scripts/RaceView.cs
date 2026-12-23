using System.Collections.Generic;
using UnityEngine;

namespace TurboCursa
{
    public class RaceView
    {
        const float Half = 7f, Step = 4f, Back = 16f;
        const int Segments = 100;
        public readonly Race Game;
        /// <summary>The other player in Versus.</summary>
        public RaceView Rivalled;
        readonly Transform ghost;
        readonly Dictionary<Pickup, Transform> items = new Dictionary<Pickup, Transform>();
        readonly Material ground, kerb;
        int land = -1;
        public readonly Camera Cam;
        readonly Transform root, player;
        readonly List<Transform> cars = new List<Transform>();
        readonly List<(Transform t, float d, float x)> scenery = new List<(Transform, float, float)>();
        readonly Mesh mesh;
        readonly Vector3[] centres = new Vector3[Segments + 1];
        readonly Light head;
        // strips across the road: left and right edge, height, sub-mesh
        static readonly float[,] Strips =
        {
            { -60, -9.2f, -0.05f, 0 }, { 9.2f, 60, -0.05f, 0 },
            { -9.2f, -7.6f, 0, 1 }, { 7.6f, 9.2f, 0, 1 },
            { -7.6f, -7f, 0.01f, 3 }, { 7f, 7.6f, 0.01f, 3 },
            { -7f, 7f, 0, 2 },
            { -2.45f, -2.25f, 0.015f, 4 }, { 2.25f, 2.45f, 0.015f, 4 },
        };

        public RaceView(RaceMode mode, int seed, float originX, Rect rect, int paint)
        {
            Game = new Race(mode, seed);
            root = Gfx.Group("Race", null);
            root.position = new Vector3(originX, 0, 0);
            Cam = Gfx.NewCamera(root, rect);
            // own copies: each landscape repaints them
            ground = new Material(Gfx.Mat(0x2f6b3c, 0.1f));
            kerb = new Material(Gfx.Mat(0xb03a34, 0.3f));

            var road = new GameObject("Road", typeof(MeshFilter), typeof(MeshRenderer));
            road.transform.SetParent(root, false);
            mesh = new Mesh { indexFormat = UnityEngine.Rendering.IndexFormat.UInt32 };
            mesh.MarkDynamic();
            road.GetComponent<MeshFilter>().sharedMesh = mesh;
            road.GetComponent<MeshRenderer>().sharedMaterials = new[]
            {
                ground, kerb, Gfx.Mat(0x2e2e36, 0.6f, 0.1f),
                Gfx.Mat(0xf2f2f2, 0.4f, 0, 0.3f), Gfx.Mat(0xf2e9d8, 0.4f, 0, 0.2f),
            };

            player = Gfx.Car(root, paint);
            if (mode == RaceMode.Versus) ghost = Gfx.Car(root, paint == 0xd7263d ? 0x1fa6a0 : 0xd7263d);
            int[] paints = { 0x1fa6a0, 0x7b5cd6, 0xffc83d, 0x2f7fb8, 0xf2f2f2, 0x2a2f3a, 0xe8682c, 0x3fa34d, 0xc73a8a, 0x8fa0b8, 0x6a3ad0 };
            Game.Start();
            // side by side on the grid, not inside each other
            if (mode == RaceMode.Versus) Game.X = paint == 0xd7263d ? -0.45f : 0.45f;
            for (int i = 0; i < Game.Others.Count; i++) cars.Add(Gfx.Car(root, Game.Others[i] == Game.Thief ? 0x101014 : paints[i % paints.Length]));

            int n = 0;
            for (float d = 0; d < Segments * Step; d += 12f, n++)
            {
                foreach (int side in new[] { -1, 1 })
                {
                    bool lamp = n % 4 == 0;
                    var t = lamp ? Gfx.Lamp(root) : (side > 0 && n % 3 == 1) ? Gfx.House(root, n) : Gfx.Palm(root);
                    float x = lamp ? 10f : t.name == "House" ? 19f : 12f + (n * 5 % 7);
                    scenery.Add((t, d, side * x));
                }
            }

            head = Gfx.Group("Headlight", player).gameObject.AddComponent<Light>();
            head.type = LightType.Spot; head.range = 60; head.spotAngle = 70;
            head.color = Gfx.Hex(0xfff0c8);
            head.transform.localPosition = new Vector3(0, 0.9f, 2.2f);
            head.transform.localEulerAngles = new Vector3(6, 0, 0);
        }

        /// <summary>Road centre z metres ahead of the player.</summary>
        Vector3 At(float z)
        {
            float f = Mathf.Clamp((z + Back) / Step, 0, Segments - 0.001f);
            int i = (int)f;
            return Vector3.Lerp(centres[i], centres[i + 1], f - i);
        }

        void BuildRoad()
        {
            float d = Game.Dist;
            float x = 0, dx = 0, h0 = Game.Height(d);
            int zero = (int)(Back / Step);
            for (int i = 0; i <= Segments; i++)
            {
                float z = i * Step - Back;
                if (i > zero)
                {
                    dx += Game.Curve(d + z) * Step;
                    x += dx * Step;
                }
                centres[i] = new Vector3(i > zero ? x : 0, Game.Height(d + z) - h0, z);
            }

            var verts = new List<Vector3>();
            var tris = new List<int>[5];
            for (int s = 0; s < 5; s++) tris[s] = new List<int>();
            for (int i = 0; i < Segments; i++)
            {
                int stripe = Mathf.FloorToInt((d + i * Step - Back - d % Step) / Step);
                for (int k = 0; k < Strips.GetLength(0); k++)
                {
                    int sub = (int)Strips[k, 3];
                    if (sub == 4 && stripe % 3 == 0) continue;   // dashed lane lines
                    if (sub == 1 && stripe % 2 == 0) sub = 3;    // red and white kerbs
                    // shift by the distance already run inside one step, so stripes move
                    float a = i * Step - Back - d % Step, b = a + Step;
                    Vector3 p = At(a), q = At(b);
                    int v = verts.Count;
                    float y = Strips[k, 2];
                    verts.Add(new Vector3(p.x + Strips[k, 0], p.y + y, a));
                    verts.Add(new Vector3(q.x + Strips[k, 0], q.y + y, b));
                    verts.Add(new Vector3(q.x + Strips[k, 1], q.y + y, b));
                    verts.Add(new Vector3(p.x + Strips[k, 1], p.y + y, a));
                    tris[sub].AddRange(new[] { v, v + 1, v + 2, v, v + 2, v + 3 });
                }
            }
            mesh.Clear();
            mesh.SetVertices(verts);
            mesh.subMeshCount = 5;
            for (int s = 0; s < 5; s++) mesh.SetTriangles(tris[s], s);
            mesh.RecalculateNormals();
            mesh.RecalculateBounds();
        }

        Transform MakeItem()
        {
            var g = Gfx.Group("Item", root);
            if (Game.Mode == RaceMode.Slalom)
                for (int i = 0; i < 12; i++)
                {
                    float a = i * Mathf.PI / 6;
                    Gfx.Ball(g, Mathf.Cos(a) * 1.9f, 1.9f + Mathf.Sin(a) * 1.9f, 0, 0.45f, Gfx.Mat(0x40e0ff, 0.8f, 0, 3f));
                }
            else if (Game.Mode == RaceMode.Sunrise)
            {
                Gfx.Box(g, 0, 1f, 0, 1f, 1.3f, 0.6f, Gfx.Mat(0xe23b3b, 0.7f, 0.3f, 1f));
                Gfx.Box(g, 0.2f, 1.8f, 0, 0.3f, 0.3f, 0.3f, Gfx.Mat(0xf2f2f2, 0.7f, 0.5f));
            }
            else Gfx.Ball(g, 0, 1f, 0, 1.1f, Gfx.Mat(0xffd030, 0.9f, 0.2f, 3f));
            return g;
        }

        void Place(Transform t, float z, float x)
        {
            bool visible = z > -Back && z < Segments * Step - Back - Step;
            t.gameObject.SetActive(visible);
            if (!visible) return;
            Vector3 p = At(z), ahead = At(z + Step);
            t.localPosition = p + new Vector3(x, 0, 0);
            var dir = ahead - p;
            if (dir.sqrMagnitude > 0.001f) t.localRotation = Quaternion.LookRotation(dir);
        }

        public void Tick(float dt, Controls c)
        {
            Game.Update(dt, c);
            float d = Game.Dist, span = Segments * Step;
            if (land != Game.Land)
            {
                land = Game.Land;
                int[] grass = { 0x2f6b3c, 0xc79a5a, 0xdfe8f2, 0x2a2a34 };
                int[] edge = { 0xb03a34, 0x8a5a32, 0x3a6ab0, 0x40e0a0 };
                ground.SetColor("_Color", Gfx.Hex(grass[land]));
                kerb.SetColor("_Color", Gfx.Hex(edge[land]));
                // palms only by the sea, houses only near the city and the coast
                foreach (var (t, _, _) in scenery) t.localScale = t.name == "Palm" && land == 2 ? new Vector3(0.7f, 0.5f, 0.7f) : t.name == "House" && land == 1 ? new Vector3(0.7f, 0.5f, 0.7f) : Vector3.one;
            }
            BuildRoad();
            Place(player, 0, Game.X * Half);
            float steer = (c.Right ? 1f : 0f) - (c.Left ? 1f : 0f);
            if (Game.Screen == Screen.Run) player.localRotation *= Quaternion.Euler(0, steer * 6f, -steer * 2f);
            for (int i = 0; i < cars.Count; i++)
            {
                bool any = i < Game.Others.Count;
                cars[i].gameObject.SetActive(any);
                if (any) Place(cars[i], Game.Others[i].Dist - d, Game.Others[i].X * Half);
            }
            if (ghost != null && Rivalled != null) Place(ghost, Rivalled.Game.Dist - d, Rivalled.Game.X * Half);
            var live = new HashSet<Pickup>(Game.Items);
            var gone = new List<Pickup>();
            foreach (var kv in items) if (!live.Contains(kv.Key)) gone.Add(kv.Key);
            foreach (var k in gone) { Object.Destroy(items[k].gameObject); items.Remove(k); }
            foreach (var p in Game.Items)
            {
                if (!items.TryGetValue(p, out var g)) items[p] = g = MakeItem();
                Place(g, p.Dist - d, p.X * Half);
                if (g.gameObject.activeSelf) g.localRotation *= Quaternion.Euler(0, Time.time * 120f, 0);
            }
            foreach (var (t, at, x) in scenery) Place(t, Mathf.Repeat(at - d + Back, span) - Back, x);

            var cam = new Vector3(Game.X * Half * 0.85f, 3.2f, -8.5f);
            Cam.transform.localPosition = Vector3.Lerp(Cam.transform.localPosition, cam, 1 - Mathf.Exp(-9 * dt));
            var look = At(22f) + new Vector3(Game.X * Half * 0.5f, 1.2f, 0);
            Cam.transform.localRotation = Quaternion.Slerp(Cam.transform.localRotation,
                Quaternion.LookRotation(look - Cam.transform.localPosition), 1 - Mathf.Exp(-7 * dt));
            float speed = Game.Speed / Race.TurboSpeed;
            Cam.fieldOfView = 58 + speed * 22 + (Game.TurboLeft > 0 ? 6 : 0);
            Cam.GetComponent<PostFx>().Blur = Mathf.Max(0, speed - 0.4f) * 0.3f + (Game.TurboLeft > 0 ? 0.12f : 0);
            head.intensity = 0.5f + Game.Night * 3f;
        }

        public void Destroy() => Object.Destroy(root.gameObject);
    }
}
