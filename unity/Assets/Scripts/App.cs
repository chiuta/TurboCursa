using System.Collections.Generic;
using UnityEngine;

namespace TurboCursa
{
    /// <summary>Menu, input (keys and touch), HUD and sound. Starts by itself in any scene.</summary>
    public class App : MonoBehaviour
    {
        const int Games = 19, Faleza = 13, FalezaDuel = 14, ArenaOne = 15, ArenaTwo = 16, EscapeOne = 17, EscapeTwo = 18;
        /// <summary>-1 is the menu, else a row of Text.Table (0..12 are the road modes).</summary>
        int game = -1, pick;
        RaceView race, race2;
        RunnerView one, two;
        ArenaView arena;
        EscapeView escape;
        Sound sound;
        GUIStyle big, small, mid, button;
        // what was heard last frame, to play each effect once
        int lastShells, lastJumps, lastTurbos, lastHits;
        bool wasOver;

        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
        static void Boot()
        {
            foreach (var c in Camera.allCameras) Destroy(c.gameObject);
            foreach (var l in FindObjectsOfType<Light>()) Destroy(l.gameObject);
            var go = new GameObject("TurboCursa");
            go.AddComponent<AudioListener>();
            go.AddComponent<App>();
        }

        void Awake()
        {
            Gfx.SetupWorld();
            sound = gameObject.AddComponent<Sound>();
            Application.targetFrameRate = 120;
            var l = Application.systemLanguage;
            var langs = new List<SystemLanguage> { SystemLanguage.English, SystemLanguage.Romanian, SystemLanguage.French, SystemLanguage.Italian, SystemLanguage.Spanish, SystemLanguage.Portuguese, SystemLanguage.German, SystemLanguage.Hungarian };
            Text.Lang = PlayerPrefs.GetInt("lang", Mathf.Max(0, langs.IndexOf(l)));
            Show(-1);
        }

        static string T(int i) => Text.T(i);
        static int Today => (int)(System.DateTime.UtcNow - new System.DateTime(2026, 1, 1)).TotalDays;

        void Show(int g)
        {
            race?.Destroy(); race2?.Destroy(); one?.Destroy(); two?.Destroy(); arena?.Destroy(); escape?.Destroy();
            race = null; race2 = null; one = null; two = null; arena = null; escape = null;
            game = g;
            wasOver = false;
            lastShells = lastJumps = lastHits = 0;
            lastTurbos = 3;
            int seed = System.Environment.TickCount & 0xffff;
            var full = new Rect(0, 0, 1, 1);
            var left = new Rect(0, 0, 0.498f, 1);
            var right = new Rect(0.502f, 0, 0.498f, 1);
            if (g == (int)RaceMode.Versus)
            {
                race = new RaceView(RaceMode.Versus, seed, 0, left, 0xd7263d);
                race2 = new RaceView(RaceMode.Versus, seed, 3000, right, 0x1fa6a0);
                race.Rivalled = race2; race2.Rivalled = race;
            }
            else if (g >= 0 && g < Faleza) race = new RaceView((RaceMode)g, g == (int)RaceMode.Daily ? Today : g + 3, 0, full, 0xd7263d);
            else if (g == FalezaDuel)
            {
                one = new RunnerView(seed, 0x1fa6a0, 0xffd166, 0, left);
                two = new RunnerView(seed, 0x7b5cd6, 0xf2f2f2, 2000, right);
                one.Game.Start(); two.Game.Start();
            }
            else if (g == ArenaOne || g == ArenaTwo) arena = new ArenaView(g == ArenaTwo ? 2 : 1, seed);
            else if (g == EscapeOne || g == EscapeTwo) escape = new EscapeView(g == EscapeOne, seed);
            else
            {
                // Faleza, also shown behind the menu
                var save = new Runner(0);
                save.Load(PlayerPrefs.GetString("faleza", ""));
                int[] jackets = { 0x1fa6a0, 0x7b5cd6, 0xd7263d, 0xffc83d }, helmets = { 0xffd166, 0xf2f2f2, 0x222244, 0xffffff };
                one = new RunnerView(seed, jackets[save.Outfit], helmets[save.Outfit], 0, full);
                one.Game.Load(save.Save());
                if (g == Faleza) one.Game.Start();
            }
        }

        // ---- input ----

        // Keys come from IMGUI events: these work with both of Unity's input systems.
        static readonly HashSet<KeyCode> held = new HashSet<KeyCode>();
        static readonly HashSet<KeyCode> pressed = new HashSet<KeyCode>();
        static bool Held(KeyCode k) => held.Contains(k) || pressed.Contains(k);
        static bool Down(KeyCode k) => pressed.Contains(k);
        readonly List<Vector2> fingers = new List<Vector2>();
        bool touchSeen, tapped, mouse;
        Vector2 mouseAt;

        void Keys()
        {
            var e = Event.current;
            if (e.type == EventType.KeyDown && e.keyCode != KeyCode.None && held.Add(e.keyCode)) pressed.Add(e.keyCode);
            if (e.type == EventType.KeyUp) held.Remove(e.keyCode);
            if (e.type == EventType.MouseDown) { mouse = true; tapped = true; }
            if (e.type == EventType.MouseUp) mouse = false;
            if (e.isMouse) mouseAt = e.mousePosition;
        }

        void OnApplicationFocus(bool focus) { if (!focus) { held.Clear(); mouse = false; } }

        /// <summary>Finger positions in the 1280x720 space of the interface.</summary>
        void ReadTouches()
        {
            fingers.Clear();
            float k = Mathf.Min(UnityEngine.Screen.width / 1280f, UnityEngine.Screen.height / 720f);
            var off = new Vector2((UnityEngine.Screen.width - 1280 * k) / 2, (UnityEngine.Screen.height - 720 * k) / 2);
            try
            {
                for (int i = 0; i < Input.touchCount; i++)
                {
                    var p = Input.GetTouch(i).position;
                    fingers.Add((new Vector2(p.x, UnityEngine.Screen.height - p.y) - off) / k);
                    touchSeen = true;
                }
            }
            catch (System.InvalidOperationException) { /* new input system only: the mouse events below still give one finger */ }
            if (fingers.Count == 0 && mouse) fingers.Add((mouseAt - off) / k);
        }

        static readonly Rect PadLeft = new Rect(30, 570, 130, 120), PadRight = new Rect(180, 570, 130, 120),
            PadUp = new Rect(1120, 440, 130, 120), PadDown = new Rect(1120, 570, 130, 120), PadTurbo = new Rect(970, 570, 130, 120),
            MenuPad = new Rect(1180, 10, 90, 60);

        bool Finger(Rect r)
        {
            foreach (var f in fingers) if (r.Contains(f)) return true;
            return false;
        }

        Controls Read(bool wasd, bool arrows)
        {
            var c = new Controls();
            if (arrows)
            {
                c.Left |= Held(KeyCode.LeftArrow); c.Right |= Held(KeyCode.RightArrow);
                c.Up |= Held(KeyCode.UpArrow); c.Down |= Held(KeyCode.DownArrow);
                c.Turbo |= Held(KeyCode.Space);
            }
            if (wasd)
            {
                c.Left |= Held(KeyCode.A); c.Right |= Held(KeyCode.D);
                c.Up |= Held(KeyCode.W); c.Down |= Held(KeyCode.S);
                c.Turbo |= Held(KeyCode.Q);
            }
            // the on-screen pad drives the first player only
            if (touchSeen && (wasd || game != FalezaDuel))
            {
                c.Left |= Finger(PadLeft); c.Right |= Finger(PadRight);
                c.Up |= Finger(PadUp); c.Down |= Finger(PadDown);
                c.Turbo |= Finger(PadTurbo);
            }
            return c;
        }

        // ---- frame ----

        void Update()
        {
            ReadTouches();
            float dt = Time.deltaTime;
            bool enter = Down(KeyCode.Return) || Down(KeyCode.KeypadEnter);
            if (Down(KeyCode.M)) sound.ToggleMute();
            float night = 0;
            bool over = false;
            sound.Engine(0, false);
            if (game < 0)
            {
                if (Down(KeyCode.UpArrow)) pick = (pick + Games - 1) % Games;
                if (Down(KeyCode.DownArrow)) pick = (pick + 1) % Games;
                if (Down(KeyCode.L)) { Text.Lang = (Text.Lang + 1) % 8; PlayerPrefs.SetInt("lang", Text.Lang); }
                if (Down(KeyCode.C)) { var r = one.Game; r.NextOutfit(); PlayerPrefs.SetString("faleza", r.Save()); Show(-1); }
                one.Tick(dt, default);
                if (enter) Show(pick);
            }
            else if (race != null)
            {
                var g = race.Game;
                if (Down(KeyCode.P)) { g.TogglePause(); race2?.Game.TogglePause(); }
                race.Tick(dt, race2 != null ? Read(true, false) : Read(true, true));
                race2?.Tick(dt, Read(false, true));
                night = g.Night;
                sound.Engine(g.Speed / Race.TurboSpeed, g.Screen == Screen.Run);
                if (g.Turbos < lastTurbos) sound.Play(sound.Turbo);
                if (g.Hits > lastHits) sound.Play(sound.Crash);
                if (g.Score > lastShells + 9 && (g.Mode == RaceMode.Collector || g.Mode == RaceMode.Slalom)) sound.Play(sound.Pick);
                lastTurbos = g.Turbos; lastHits = g.Hits; lastShells = g.Score;
                // Versus ends as soon as one car crosses the line
                if (race2 != null && (g.Screen == Screen.Over) != (race2.Game.Screen == Screen.Over))
                {
                    if (g.Screen != Screen.Over) g.Screen = Screen.Over; else race2.Game.Screen = Screen.Over;
                }
                over = g.Screen == Screen.Over;
                if (over && !wasOver) sound.Play(g.Won ? sound.Win : sound.Crash);
            }
            else if (one != null)
            {
                if (Down(KeyCode.P)) { one.Game.TogglePause(); two?.Game.TogglePause(); }
                one.Tick(dt, two != null ? Read(true, false) : Read(true, true));
                two?.Tick(dt, Read(false, true));
                var g = one.Game;
                night = two != null ? Mathf.Max(g.Night, two.Game.Night) : g.Night;
                if (g.Shells > lastShells) sound.Play(sound.Pick);
                if (g.Jumps > lastJumps) sound.Play(sound.Jump);
                lastShells = g.Shells; lastJumps = g.Jumps;
                over = g.Screen == Screen.Over && (two == null || two.Game.Screen == Screen.Over);
                if (over && !wasOver)
                {
                    sound.Play(sound.Crash);
                    if (two == null) { PlayerPrefs.SetString("faleza", g.Save()); PlayerPrefs.Save(); }
                }
                if (over && enter && two == null && g.OverTime > 0.6f) { g.Start(); lastShells = lastJumps = 0; over = false; enter = false; }
            }
            else if (arena != null)
            {
                if (Down(KeyCode.P)) arena.Game.TogglePause();
                float before = arena.Game.Players[0].R;
                arena.Tick(dt, game == ArenaTwo ? Read(true, false) : Read(true, true), Read(false, true));
                if (arena.Game.Players[0].R > before + 0.02f) sound.Play(sound.Pick);
                night = 0.85f;
                over = arena.Game.Screen == Screen.Over;
                if (over && !wasOver) sound.Play(arena.Game.Rank(0) == 1 ? sound.Win : sound.Crash);
            }
            else
            {
                if (Down(KeyCode.P)) escape.Game.TogglePause();
                bool grounded = escape.Game.Players[0].Grounded;
                escape.Tick(dt, game == EscapeTwo ? Read(true, false) : Read(true, true), Read(false, true));
                if (grounded && !escape.Game.Players[0].Grounded) sound.Play(sound.Jump);
                night = 0.6f;
                over = escape.Game.Screen == Screen.Over;
                if (over && !wasOver) sound.Play(sound.Win);
            }
            Gfx.SetNight(night);
            wasOver = over;
            bool menuTap = tapped && touchSeen && Finger(MenuPad);
            if (game >= 0 && (Down(KeyCode.Escape) || menuTap)) { PlayerPrefs.Save(); Show(-1); }
            else if (over && (enter || (tapped && touchSeen)) && !(one != null && two == null)) Show(game);
            else if (over && tapped && touchSeen && one != null && two == null && one.Game.OverTime > 0.6f) one.Game.Start();
            pressed.Clear();
            tapped = false;
        }

        // ---- interface ----

        void Label(float y, string text, GUIStyle s, float x = 0, float w = 1280)
        {
            var c = GUI.color;
            GUI.color = new Color(0, 0, 0, 0.6f);
            GUI.Label(new Rect(x + 2, y + 2, w, 90), text, s);
            GUI.color = c;
            GUI.Label(new Rect(x, y, w, 90), text, s);
        }

        void OnGUI()
        {
            Keys();
            if (big == null)
            {
                big = new GUIStyle(GUI.skin.label) { fontSize = 62, fontStyle = FontStyle.Bold, alignment = TextAnchor.UpperCenter };
                mid = new GUIStyle(big) { fontSize = 30 };
                small = new GUIStyle(big) { fontSize = 20 };
                big.normal.textColor = mid.normal.textColor = small.normal.textColor = Color.white;
                button = new GUIStyle(GUI.skin.button) { fontSize = 28 };
            }
            float k = Mathf.Min(UnityEngine.Screen.width / 1280f, UnityEngine.Screen.height / 720f);
            GUI.matrix = Matrix4x4.TRS(new Vector3((UnityEngine.Screen.width - 1280 * k) / 2, (UnityEngine.Screen.height - 720 * k) / 2, 0), Quaternion.identity, new Vector3(k, k, 1));

            if (game < 0) Menu();
            else if (race != null)
            {
                if (race2 != null) { RaceHud(race.Game, 0, 640); RaceHud(race2.Game, 640, 640); }
                else RaceHud(race.Game, 0, 1280);
            }
            else if (one != null)
            {
                if (two == null) RunnerHud(one.Game, 0, 1280);
                else
                {
                    RunnerHud(one.Game, 0, 640);
                    RunnerHud(two.Game, 640, 640);
                    if (wasOver)
                    {
                        int a = one.Game.Score, b = two.Game.Score;
                        Label(440, a == b ? "=" : T(30) + " " + (a > b ? 1 : 2) + ": " + T(26), mid);
                    }
                }
            }
            else if (arena != null) ArenaHud(arena.Game);
            else
            {
                var g = escape.Game;
                Label(16, g.Time.ToString("0.0") + " s", mid);
                if (g.Time < 12) Label(670, T(41), small);
                if (g.Screen == Screen.Over)
                    Label(240, game == EscapeTwo ? T(30) + " " + (g.Winner + 1) + ": " + T(26) : g.Winner == 0 ? T(26) : T(27), big);
                if (g.Screen == Screen.Paused) Label(260, T(21), big);
            }

            if (game >= 0 && wasOver) Label(620, T(20), small);
            if (game >= 0 && touchSeen)
            {
                GUI.Box(PadLeft, "◀", button); GUI.Box(PadRight, "▶", button);
                GUI.Box(PadUp, "▲", button); GUI.Box(PadDown, "▼", button); GUI.Box(PadTurbo, "TURBO", button);
                GUI.Box(MenuPad, "≡", button);
            }
        }

        void Menu()
        {
            Label(30, "TURBOCURSA 3D", big);
            for (int i = 0; i < Games; i++)
            {
                var r = new Rect(i < 13 ? 250 : 660, 140 + (i < 13 ? i : i - 13) * 34, 370, 33);
                GUI.color = i == pick ? Color.yellow : Color.white;
                if (GUI.Button(r, T(i))) { pick = i; Show(i); }
            }
            GUI.color = Color.white;
            var s = one.Game;
            Label(380, "Faleza · " + T(38) + " " + s.Best + " · " + T(37) + " " + s.Rank, small, 660, 370);
            Label(410, T(31) + " " + s.Bank + " · " + T(39), small, 660, 370);
            Label(440, "Top: " + string.Join("  ", s.Top), small, 660, 370);
            if (GUI.Button(new Rect(660, 490, 370, 36), Text.Names[Text.Lang])) { Text.Lang = (Text.Lang + 1) % 8; PlayerPrefs.SetInt("lang", Text.Lang); }
            Label(640, T(19), small);
            Label(670, T(40), small);
        }

        void RaceHud(Race g, float x, float w)
        {
            string top = g.Others.Count > 0 && g.Thief == null ? T(22) + " " + g.Place + "/" + (g.Others.Count + 1) + "   " : "";
            top += T(23) + " " + (g.Timed ? Mathf.CeilToInt(g.Clock).ToString() : g.Time.ToString("0.0"));
            if (g.Mode == RaceMode.Collector || g.Mode == RaceMode.Slalom) top += "   " + T(24) + " " + g.Score;
            if (g.Mode == RaceMode.Sunrise) top += "   " + T(28) + " " + (int)g.Fuel + "%";
            if (g.Thief != null) top += "   " + T(29) + " " + (int)g.Gap + " m  " + g.Hits + "/5";
            Label(16, top, mid, x, w);
            Label(660, (int)(g.Speed * 3.6f) + " km/h   Turbo ×" + g.Turbos, mid, x, w);
            if (g.Countdown > 0 && g.Screen == Screen.Run) Label(250, Mathf.CeilToInt(g.Countdown).ToString(), big, x, w);
            if (g.Banner > 0) Label(180, g.Thief != null ? g.Hits + "/5" : T(25), mid, x, w);
            if (g.Screen == Screen.Paused) Label(260, T(21), big, x, w);
            if (g.Screen == Screen.Over)
            {
                bool won = g.Mode == RaceMode.Versus ? g.Dist >= g.Goal : g.Won;
                Label(240, won ? T(26) : T(27), big, x, w);
                Label(330, T(24) + " " + g.Score + "   " + g.Time.ToString("0.0") + " s", mid, x, w);
            }
        }

        void RunnerHud(Runner g, float x, float w)
        {
            Label(16, g.Score + "  ×" + g.Points, mid, x, w);
            Label(56, T(31) + " " + g.Shells + "   " + (int)g.Dist + " m", small, x, w);
            string power = (g.MagnetLeft > 0 ? T(35) + " " + Mathf.CeilToInt(g.MagnetLeft) + "  " : "")
                + (g.Shield ? T(36) + "  " : "") + (g.DoubleLeft > 0 ? "×2 " + Mathf.CeilToInt(g.DoubleLeft) : "");
            if (power.Length > 0) Label(84, power, small, x, w);
            if (two == null)
            {
                int[] names = { 31, 34, 24, 32, 33 };
                for (int i = 0; i < 3; i++)
                    Label(112 + i * 26, (g.Done[i] ? "✓ " : "") + T(names[g.MissionKind(i)]) + " " + Mathf.Min(g.Progress(i), g.Goal(i)) + "/" + g.Goal(i), small, 0, 320);
            }
            if (g.Screen == Screen.Paused) Label(260, T(21), mid, x, w);
            if (g.Screen == Screen.Over)
            {
                Label(240, T(27), big, x, w);
                Label(330, T(24) + " " + g.Score + (two == null ? "   " + T(38) + " " + g.Best : ""), mid, x, w);
            }
        }

        void ArenaHud(Arena g)
        {
            Label(16, Mathf.CeilToInt(Mathf.Max(0, g.Left)) + " s   " + T(22) + " " + g.Rank(0) + "/" + g.Players.Count, mid);
            if (g.Left > Arena.Length - 8) Label(670, T(42), small);
            if (g.Screen == Screen.Paused) Label(260, T(21), big);
            if (g.Screen != Screen.Over) return;
            if (game == ArenaTwo)
            {
                float a = g.Players[0].Gone ? 0 : g.Players[0].R, b = g.Players[1].Gone ? 0 : g.Players[1].R;
                Label(240, T(30) + " " + (a >= b ? 1 : 2) + ": " + T(26), big);
            }
            else Label(240, g.Rank(0) == 1 && !g.Players[0].Gone ? T(26) : T(27), big);
        }
    }
}
