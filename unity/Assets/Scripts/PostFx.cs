using UnityEngine;

namespace TurboCursa
{
    /// <summary>HDR bloom, ACES tone mapping, vignette and speed blur.</summary>
    [RequireComponent(typeof(Camera))]
    public class PostFx : MonoBehaviour
    {
        public float Blur;
        Material mat;
        readonly RenderTexture[] mips = new RenderTexture[6];

        void Awake() { mat = new Material(Resources.Load<Shader>("Shaders/Post")); }

        void OnRenderImage(RenderTexture src, RenderTexture dst)
        {
            int w = src.width, h = src.height;
            for (int i = 0; i < mips.Length; i++)
            {
                w = Mathf.Max(2, w / 2); h = Mathf.Max(2, h / 2);
                mips[i] = RenderTexture.GetTemporary(w, h, 0, RenderTextureFormat.DefaultHDR);
                mips[i].filterMode = FilterMode.Bilinear;
                Graphics.Blit(i == 0 ? src : mips[i - 1], mips[i], mat, i == 0 ? 0 : 1);
            }
            for (int i = mips.Length - 1; i > 0; i--) Graphics.Blit(mips[i], mips[i - 1], mat, 2);
            mat.SetTexture("_Bloom", mips[0]);
            mat.SetFloat("_Blur", Blur);
            Graphics.Blit(src, dst, mat, 3);
            foreach (var m in mips) RenderTexture.ReleaseTemporary(m);
        }
    }
}
