using System;
using UnityEngine;

namespace TurboCursa
{
    /// <summary>All sound is synthesised here: engine loop, effects and a short looping tune.</summary>
    public class Sound : MonoBehaviour
    {
        const int Rate = 22050;
        AudioSource engine, music, fx;
        public AudioClip Pick, Jump, Crash, Turbo, Win;
        public bool Muted { get; private set; }

        static AudioClip Make(string name, float seconds, Func<float, float> wave)
        {
            var data = new float[(int)(Rate * seconds)];
            for (int i = 0; i < data.Length; i++) data[i] = Mathf.Clamp(wave((float)i / Rate), -1f, 1f);
            var clip = AudioClip.Create(name, data.Length, 1, Rate, false);
            clip.SetData(data, 0);
            return clip;
        }

        static float Sin(float hz, float t) => Mathf.Sin(2 * Mathf.PI * hz * t);

        AudioSource Source(bool loop, float volume)
        {
            var s = gameObject.AddComponent<AudioSource>();
            s.loop = loop; s.volume = volume; s.playOnAwake = false;
            return s;
        }

        void Awake()
        {
            var noise = new System.Random(3);
            Func<float> N = () => (float)noise.NextDouble() * 2 - 1;
            engine = Source(true, 0);
            // whole numbers of cycles in one second, so the loop has no click
            engine.clip = Make("engine", 1f, t => 0.5f * ((t * 70 % 1f) - 0.5f) + 0.3f * Sin(140, t) + 0.2f * Sin(35, t));
            int[] tune = { 0, 4, 7, 11, 9, 7, 4, 2, 0, 4, 9, 12, 11, 7, 5, 4 };
            music = Source(true, 0.18f);
            music.clip = Make("tune", tune.Length * 0.25f, t =>
            {
                int i = (int)(t / 0.25f) % tune.Length;
                float u = t % 0.25f, env = Mathf.Exp(-u * 9);
                float hz = 220f * Mathf.Pow(2, tune[i] / 12f), bass = 55f * Mathf.Pow(2, tune[i / 4 * 4] / 12f);
                return 0.6f * Sin(hz, u) * env + 0.3f * Sin(bass, u) * Mathf.Exp(-u * 4) + (i % 4 == 2 ? 0.25f * N() * Mathf.Exp(-u * 40) : 0);
            });
            fx = Source(false, 0.6f);
            Pick = Make("pick", 0.15f, t => Sin(880 + t * 3000, t) * (1 - t / 0.15f) * 0.5f);
            Jump = Make("jump", 0.2f, t => Sin(300 + t * 1200, t) * (1 - t / 0.2f) * 0.4f);
            Crash = Make("crash", 0.7f, t => (N() * 0.7f + Sin(60, t)) * Mathf.Exp(-t * 6));
            Turbo = Make("turbo", 0.8f, t => N() * 0.35f * Mathf.Sin(Mathf.PI * t / 0.8f) + Sin(200 + 500 * t, t) * 0.2f);
            Win = Make("win", 0.8f, t => Sin(t < 0.2f ? 523 : t < 0.4f ? 659 : t < 0.6f ? 784 : 1047, t) * 0.4f);
            music.Play();
            engine.Play();
        }

        public void Play(AudioClip c) { if (!Muted) fx.PlayOneShot(c); }

        /// <summary>speed 0..1; 0 with running false silences the engine.</summary>
        public void Engine(float speed, bool running)
        {
            engine.volume = running ? 0.12f + speed * 0.2f : 0;
            engine.pitch = 0.6f + speed * 2.2f;
        }

        public void ToggleMute()
        {
            Muted = !Muted;
            AudioListener.volume = Muted ? 0 : 1;
        }
    }
}
