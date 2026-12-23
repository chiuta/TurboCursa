using System.Collections.Generic;
using UnityEngine;

namespace TurboCursa
{
    public class RunnerView
    {
        const float Lane = 2.2f, Span = 208f;
        public readonly Runner Game;
        public readonly Camera Cam;
        readonly Transform root, courier, body, sea, shield;
        readonly Dictionary<Thing, Transform> shown = new Dictionary<Thing, Transform>();
        readonly List<(Transform t, float z)> scenery = new List<(Transform, float)>();
        readonly Light head;
        readonly Material water;

        public RunnerView(int seed, int jacket, int helmet, float originX, Rect rect)
        {
            Game = new Runner(seed);
            root = Gfx.Group("Runner", null);
            root.position = new Vector3(originX, 0, 0);
            Cam = Gfx.NewCamera(root, rect);

            Gfx.Box(root, 0, -0.25f, 90, 8f, 0.5f, 240, Gfx.Mat(0x4a4650, 0.45f));
            Gfx.Box(root, 5.4f, -0.15f, 90, 2.8f, 0.5f, 240, Gfx.Mat(0xc9a58c, 0.25f));
            Gfx.Box(root, -5f, -0.1f, 90, 2f, 0.6f, 240, Gfx.Mat(0xb89a80, 0.25f));
            Gfx.Box(root, 14f, -0.4f, 90, 15f, 0.5f, 240, Gfx.Mat(0x7a6458, 0.1f));
            water = new Material(Resources.Load<Shader>("Shaders/Water"));
            sea = Gfx.Shape(PrimitiveType.Plane, root, new Vector3(-106, -0.9f, 90), new Vector3(20, 1, 30), water);

            for (float z = 0; z < Span; z += 4f)
                foreach (float x in new[] { -1.1f, 1.1f })
                    Add(Gfx.Box(root, x, 0.011f, 0, 0.12f, 0.01f, 1.8f, Gfx.Mat(0xf2e9d8, 0.3f, 0, 0.25f)), z);
            for (float z = 0; z < Span; z += 2f)
            {
                var post = Gfx.Group("Rail", root);
                Gfx.Box(post, -5.9f, 0.65f, 0, 0.1f, 1f, 0.1f, Gfx.Mat(0xe9e2d4, 0.6f, 0.4f));
                Gfx.Box(post, -5.9f, 1.15f, 0, 0.14f, 0.1f, 2f, Gfx.Mat(0xe9e2d4, 0.6f, 0.4f));
                Add(post, z);
            }
            int n = 0;
            for (float z = 0; z < Span; z += 16f, n++)
            {
                var lamp = Gfx.Lamp(root); lamp.localPosition = new Vector3(-4.6f, 0, 0); Add(lamp, z);
                var palm = Gfx.Palm(root); palm.localPosition = new Vector3(5.8f, 0, 0); Add(palm, z + 8f);
            }
            n = 0;
            for (float z = 0; z < Span; z += 6.5f, n++)
            {
                var house = Gfx.House(root, n); house.localPosition = new Vector3(10.5f, 0, 0); Add(house, z);
            }

            courier = Gfx.Courier(root, jacket, helmet);
            body = courier.GetChild(0);
            shield = Gfx.Ball(courier, 0, 1f, 0, 2.4f, Gfx.Mat(0x3fd0ff, 0.9f, 0, 0.5f));
            // a ring of light under the courier instead of a see-through bubble
            shield.localScale = new Vector3(1.5f, 0.04f, 1.9f);
            shield.localPosition = new Vector3(0, 0.04f, 0);
            head = Gfx.Group("Headlight", courier).gameObject.AddComponent<Light>();
            head.type = LightType.Spot; head.range = 28; head.spotAngle = 60;
            head.color = Gfx.Hex(0xfff0c8);
            head.transform.localPosition = new Vector3(0, 1f, 0.8f);
            head.transform.localEulerAngles = new Vector3(8, 0, 0);
        }

        void Add(Transform t, float z) => scenery.Add((t, z));

        Transform Make(Thing t)
        {
            var g = Gfx.Group(t.Kind.ToString(), root);
            switch (t.Kind)
            {
                case Kind.Barrier:
                    for (int i = 0; i < 5; i++) Gfx.Box(g, -0.72f + i * 0.36f, 0.6f, 0, 0.36f, 0.3f, 0.14f, Gfx.Mat(i % 2 == 0 ? 0xe23b3b : 0xf5f5f5, 0.5f, 0, 0.3f));
                    foreach (float x in new[] { -0.8f, 0.8f }) Gfx.Box(g, x, 0.35f, 0, 0.1f, 0.7f, 0.1f, Gfx.Mat(0x333840, 0.5f, 0.6f));
                    break;
                case Kind.Line:
                    foreach (float x in new[] { -0.98f, 0.98f }) Gfx.Box(g, x, 1.1f, 0, 0.08f, 2.2f, 0.08f, Gfx.Mat(0x6b4a30));
                    Gfx.Box(g, 0, 2.18f, 0, 1.96f, 0.03f, 0.03f, Gfx.Mat(0xeeeeee));
                    int[] cloth = { 0xf4f4f4, 0x4f8fe0, 0xf0b030, 0xe0607a };
                    for (int i = 0; i < 4; i++) Gfx.Box(g, -0.66f + i * 0.44f, 1.7f, 0, 0.38f, 0.9f - i % 2 * 0.12f, 0.04f, Gfx.Mat(cloth[i], 0.1f));
                    break;
                case Kind.Van:
                    var van = Gfx.Car(g, 0x2f7fb8);
                    van.localScale = new Vector3(0.9f, 1.1f, 0.85f);
                    Gfx.Box(g, 0, 1.55f, -0.5f, 1.75f, 1.35f, 2.4f, Gfx.Mat(0xeef0f2, 0.6f, 0.1f));
                    break;
                case Kind.Ramp:
                    Gfx.Shape(PrimitiveType.Cube, g, new Vector3(0, 0.35f, 0), new Vector3(1.8f, 0.14f, 2.6f), Gfx.Mat(0x8a5a32, 0.3f), new Vector3(-17, 0, 0));
                    for (int i = 0; i < 3; i++) Gfx.Box(g, 0, 0.32f + i * 0.2f, -0.5f + i * 0.6f, 1.4f, 0.1f, 0.14f, Gfx.Mat(0x40e0a0, 0.5f, 0, 2.5f));
                    break;
                case Kind.Shell:
                    var s = Gfx.Ball(g, 0, 0.8f, 0, 0.5f, Gfx.Mat(0xffa070, 0.85f, 0.3f, 0.8f));
                    s.localScale = new Vector3(0.5f, 0.42f, 0.16f);
                    break;
                default:
                    int c = t.Kind == Kind.Magnet ? 0xff4060 : t.Kind == Kind.Shield ? 0x30c0ff : 0xffd030;
                    Gfx.Ball(g, 0, 1f, 0, 0.7f, Gfx.Mat(c, 0.9f, 0.2f, 3f));
                    Gfx.Shape(PrimitiveType.Cylinder, g, new Vector3(0, 1f, 0), new Vector3(1.1f, 0.03f, 1.1f), Gfx.Mat(0xffffff, 0.9f, 0.9f, 0.5f), new Vector3(70, 0, 0));
                    break;
            }
            return g;
        }

        public void Tick(float dt, Controls c)
        {
            Game.Update(dt, c);
            float d = Game.Dist;
            foreach (var (t, z) in scenery)
            {
                var p = t.localPosition;
                p.z = Mathf.Repeat(z - d + 12f, Span) - 12f;
                t.localPosition = p;
            }
            var live = new HashSet<Thing>(Game.Things);
            var gone = new List<Thing>();
            foreach (var kv in shown) if (!live.Contains(kv.Key)) gone.Add(kv.Key);
            foreach (var k in gone) { Object.Destroy(shown[k].gameObject); shown.Remove(k); }
            foreach (var t in Game.Things)
            {
                if (!shown.TryGetValue(t, out var g)) shown[t] = g = Make(t);
                g.localPosition = new Vector3(t.Lane * Lane, 0, t.Z - d);
                if (t.Kind >= Kind.Magnet || t.Kind == Kind.Shell) g.localRotation = Quaternion.Euler(0, Time.time * 140f, 0);
            }

            float jump = Game.JumpLeft > 0 ? Mathf.Sin((1 - Game.JumpLeft / Runner.JumpT) * Mathf.PI) * 1.6f : 0;
            float lift = Game.RampLeft > 0 ? 2.8f * Mathf.Min(1, Mathf.Min(Game.RampLeft * 3, (Runner.RampT - Game.RampLeft) * 4)) : 0;
            courier.localPosition = new Vector3(Game.X * Lane, jump + lift, 0);
            courier.localRotation = Quaternion.Euler(0, 0, (Game.X - Game.Lane) * 14f);
            bool duck = Game.SlideLeft > 0;
            body.localScale = Vector3.Lerp(body.localScale, new Vector3(1, duck ? 0.55f : 1, duck ? 1.2f : 1), dt * 18f);
            body.localPosition = new Vector3(0, Game.Screen == Screen.Run ? Mathf.Sin(d * 2.4f) * 0.025f : 0, 0);
            shield.gameObject.SetActive(Game.Shield);
            head.intensity = Game.Night * 3f;
            water.SetFloat("_Scroll", d % 10000f);

            var cam = new Vector3(Game.X * Lane * 0.65f, 3.5f + lift * 0.7f, -6.2f);
            Cam.transform.localPosition = Vector3.Lerp(Cam.transform.localPosition, cam, 1 - Mathf.Exp(-12 * dt));
            Cam.transform.localRotation = Quaternion.Euler(14, 0, 0);
            float speed = Game.Screen == Screen.Run ? Mathf.InverseLerp(16, 38, Game.Speed) : 0;
            Cam.fieldOfView = 60 + speed * 12;
            Cam.GetComponent<PostFx>().Blur = speed * 0.12f;
        }

        public void Destroy() => Object.Destroy(root.gameObject);
    }
}
