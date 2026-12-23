using System.Collections.Generic;
using UnityEngine;

namespace TurboCursa
{
    /// <summary>Everything is built from primitives in code: no imported art.</summary>
    public static class Gfx
    {
        static Shader lit;
        static readonly Dictionary<string, Material> cache = new Dictionary<string, Material>();
        public static Material Sky;

        public static Color Hex(int rgb) =>
            new Color32((byte)(rgb >> 16), (byte)(rgb >> 8), (byte)rgb, 255);

        public static Material Mat(int rgb, float smooth = 0.35f, float metal = 0f, float glow = 0f)
        {
            string key = rgb + "/" + smooth + "/" + metal + "/" + glow;
            if (cache.TryGetValue(key, out var m)) return m;
            if (lit == null) lit = Resources.Load<Shader>("Shaders/Lit");
            m = new Material(lit) { enableInstancing = true };
            m.SetColor("_Color", Hex(rgb));
            m.SetFloat("_Glossiness", smooth);
            m.SetFloat("_Metallic", metal);
            m.SetColor("_Emission", Hex(rgb).linear * glow);
            cache[key] = m;
            return m;
        }

        public static Transform Group(string name, Transform parent)
        {
            var t = new GameObject(name).transform;
            t.SetParent(parent, false);
            return t;
        }

        public static Transform Shape(PrimitiveType type, Transform parent, Vector3 pos, Vector3 scale, Material m, Vector3 euler = default)
        {
            var g = GameObject.CreatePrimitive(type);
            var col = g.GetComponent<Collider>();
            if (col != null) Object.Destroy(col);
            g.transform.SetParent(parent, false);
            g.transform.localPosition = pos;
            g.transform.localScale = scale;
            g.transform.localEulerAngles = euler;
            g.GetComponent<Renderer>().sharedMaterial = m;
            return g.transform;
        }

        public static Transform Box(Transform p, float x, float y, float z, float w, float h, float d, Material m) =>
            Shape(PrimitiveType.Cube, p, new Vector3(x, y, z), new Vector3(w, h, d), m);

        public static Transform Ball(Transform p, float x, float y, float z, float size, Material m) =>
            Shape(PrimitiveType.Sphere, p, new Vector3(x, y, z), Vector3.one * size, m);

        /// <summary>A wheel or coin whose axis is x.</summary>
        public static Transform Disc(Transform p, float x, float y, float z, float size, float width, Material m) =>
            Shape(PrimitiveType.Cylinder, p, new Vector3(x, y, z), new Vector3(size, width / 2, size), m, new Vector3(0, 0, 90));

        public static Light Sun;

        public static void SetupWorld()
        {
            QualitySettings.antiAliasing = 8;
            QualitySettings.shadows = ShadowQuality.All;
            QualitySettings.shadowResolution = ShadowResolution.VeryHigh;
            QualitySettings.shadowCascades = 4;
            QualitySettings.shadowDistance = 110f;
            QualitySettings.pixelLightCount = 8;
            QualitySettings.anisotropicFiltering = AnisotropicFiltering.ForceEnable;
            QualitySettings.vSyncCount = 1;

            Sun = new GameObject("Sun").AddComponent<Light>();
            Sun.type = LightType.Directional;
            Sun.shadows = LightShadows.Soft;
            Sun.shadowStrength = 0.8f;

            Sky = new Material(Resources.Load<Shader>("Shaders/Sky"));
            RenderSettings.skybox = Sky;
            RenderSettings.ambientMode = UnityEngine.Rendering.AmbientMode.Trilight;
            RenderSettings.fog = true;
            RenderSettings.fogMode = FogMode.ExponentialSquared;
            SetNight(0);
        }

        public static void SetNight(float n)
        {
            Sun.transform.rotation = Quaternion.Euler(Mathf.Lerp(22, 48, n), -38, 0);
            Sun.color = Color.Lerp(Hex(0xffb070), Hex(0x8fa8e8), n);
            Sun.intensity = Mathf.Lerp(1.35f, 0.45f, n);
            RenderSettings.ambientSkyColor = Color.Lerp(Hex(0x8a80b8), Hex(0x1a2448), n);
            RenderSettings.ambientEquatorColor = Color.Lerp(Hex(0xb07868), Hex(0x161c34), n);
            RenderSettings.ambientGroundColor = Color.Lerp(Hex(0x40302c), Hex(0x0a0c16), n);
            RenderSettings.fogColor = Color.Lerp(Hex(0xd98a68), Hex(0x0d1328), n);
            RenderSettings.fogDensity = 0.0075f;
            Sky.SetFloat("_Night", n);
            Sky.SetVector("_SunDir", new Vector4(0.25f, Mathf.Lerp(0.09f, 0.45f, n), 1f, 0));
            // lamps and windows light up after dusk
            foreach (var m in new[] { Mat(0xffd27a, 0.5f, 0, 1f) })
                m.SetColor("_Emission", Hex(0xffd27a).linear * Mathf.Lerp(0.25f, 2.2f, n));
        }

        public static Camera NewCamera(Transform parent, Rect rect)
        {
            var c = Group("Camera", parent).gameObject.AddComponent<Camera>();
            c.rect = rect;
            c.fieldOfView = 62;
            c.farClipPlane = 600;
            c.allowHDR = true;
            c.allowMSAA = true;
            c.renderingPath = RenderingPath.Forward;
            c.gameObject.AddComponent<PostFx>();
            return c;
        }

        // ---- models ----

        public static Transform Courier(Transform parent, int jacket, int helmet)
        {
            var root = Group("Courier", parent);
            var body = Group("Body", root);
            var frame = Mat(0x22262e, 0.7f, 0.8f);
            var tyre = Mat(0x101114, 0.2f);
            foreach (float z in new[] { -0.55f, 0.55f })
            {
                Disc(body, 0, 0.32f, z, 0.64f, 0.1f, tyre);
                Disc(body, 0, 0.32f, z, 0.4f, 0.11f, Mat(0xc8ccd4, 0.8f, 0.9f));
            }
            Box(body, 0, 0.48f, 0, 0.09f, 0.09f, 1.05f, frame);
            Box(body, 0, 0.85f, 0.5f, 0.55f, 0.06f, 0.06f, frame);
            Shape(PrimitiveType.Capsule, body, new Vector3(0, 1.15f, -0.05f), new Vector3(0.42f, 0.38f, 0.36f), Mat(jacket, 0.3f), new Vector3(25, 0, 0));
            Ball(body, 0, 1.66f, 0.17f, 0.34f, Mat(0xe0ac7e));
            Ball(body, 0, 1.75f, 0.15f, 0.38f, Mat(helmet, 0.8f, 0.1f));
            foreach (float s in new[] { -0.16f, 0.16f })
            {
                Shape(PrimitiveType.Capsule, body, new Vector3(s, 0.78f, -0.08f), new Vector3(0.15f, 0.3f, 0.15f), Mat(0x2c3550), new Vector3(-20, 0, 0));
                Shape(PrimitiveType.Capsule, body, new Vector3(s * 1.5f, 1.18f, 0.25f), new Vector3(0.11f, 0.3f, 0.11f), Mat(jacket), new Vector3(70, 0, 0));
            }
            Box(body, 0, 1.18f, -0.42f, 0.55f, 0.5f, 0.34f, Mat(0xe8682c, 0.4f));
            Box(body, 0, 1.18f, -0.6f, 0.4f, 0.06f, 0.02f, Mat(0xfff1c9, 0.5f, 0, 0.5f));
            return root;
        }

        public static Transform Car(Transform parent, int paint)
        {
            var root = Group("Car", parent);
            var p = Mat(paint, 0.9f, 0.55f);
            var glass = Mat(0x121a28, 0.97f, 0.9f);
            Box(root, 0, 0.45f, 0, 2.0f, 0.42f, 4.2f, p);
            Box(root, 0, 0.68f, 1.45f, 1.8f, 0.16f, 1.2f, p);
            Box(root, 0, 0.88f, -0.35f, 1.6f, 0.42f, 1.9f, glass);
            Box(root, 0, 1.11f, -0.45f, 1.5f, 0.08f, 1.3f, p);
            Box(root, 0, 0.98f, -1.95f, 2.0f, 0.08f, 0.45f, p);
            foreach (float s in new[] { -0.7f, 0.7f })
            {
                Box(root, s, 0.78f, -1.95f, 0.08f, 0.36f, 0.1f, p);
                Box(root, s, 0.55f, -2.11f, 0.45f, 0.13f, 0.04f, Mat(0xff1a1a, 0.6f, 0, 1.8f));
                Box(root, s, 0.55f, 2.11f, 0.45f, 0.13f, 0.04f, Mat(0xfff4d0, 0.6f, 0, 2.5f));
            }
            foreach (float x in new[] { -1.0f, 1.0f })
                foreach (float z in new[] { -1.35f, 1.35f })
                {
                    Disc(root, x, 0.38f, z, 0.76f, 0.34f, Mat(0x0c0d10, 0.2f));
                    Disc(root, x, 0.38f, z, 0.42f, 0.36f, Mat(0xd0d4dc, 0.85f, 1f));
                }
            return root;
        }

        public static Transform Palm(Transform parent)
        {
            var root = Group("Palm", parent);
            Shape(PrimitiveType.Cylinder, root, new Vector3(0, 2.2f, 0), new Vector3(0.3f, 2.2f, 0.3f), Mat(0x6b4a30, 0.1f), new Vector3(0, 0, 4));
            for (int i = 0; i < 7; i++)
            {
                var arm = Group("Leaf", root);
                arm.localPosition = new Vector3(-0.15f, 4.4f, 0);
                arm.localEulerAngles = new Vector3(18, i * 51.4f, 0);
                Shape(PrimitiveType.Sphere, arm, new Vector3(0, 0, 1.1f), new Vector3(0.55f, 0.08f, 2.3f), Mat(0x1f7a46, 0.3f));
            }
            return root;
        }

        public static Transform Lamp(Transform parent)
        {
            var root = Group("Lamp", parent);
            Shape(PrimitiveType.Cylinder, root, new Vector3(0, 2f, 0), new Vector3(0.12f, 2f, 0.12f), Mat(0x2a2f3a, 0.6f, 0.7f));
            Ball(root, 0, 4.15f, 0, 0.42f, Mat(0xffd27a, 0.5f, 0, 1f));
            return root;
        }

        public static Transform House(Transform parent, int i)
        {
            int[] walls = { 0xe8b48a, 0xd9785f, 0xf0d9a8, 0x8fb8c4, 0xc79ac0, 0xa8c49a };
            var root = Group("House", parent);
            float h = 4f + (i * 7 % 5) * 1.3f;
            Box(root, 0, h / 2, 0, 5f, h, 6.2f, Mat(walls[i % walls.Length], 0.15f));
            Box(root, 0, h + 0.2f, 0, 5.5f, 0.4f, 6.7f, Mat(0x8a3a2c, 0.2f));
            for (float y = 1.4f; y < h - 0.8f; y += 1.7f)
                for (float z = -2f; z <= 2f; z += 2f)
                {
                    bool on = ((int)(y * 3 + z + i)) % 3 != 0;
                    Box(root, -2.52f, y, z, 0.06f, 0.95f, 0.75f, on ? Mat(0xffd27a, 0.5f, 0, 1f) : Mat(0x1c2a44, 0.9f, 0.6f));
                    Box(root, -2.6f, y - 0.55f, z, 0.2f, 0.1f, 0.95f, Mat(0xf4ead8));
                }
            return root;
        }
    }
}
