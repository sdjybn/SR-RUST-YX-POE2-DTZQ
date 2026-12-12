import type { Config } from "tailwindcss";

const config: Config = {
  darkMode: ["class"],
  corePlugins: { preflight: false },
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        border: "var(--zs-bianjie-putong)",
        background: "var(--zs-beijing-yemian)",
        foreground: "var(--zs-wenzi-zhuyao)",
        primary: { DEFAULT: "var(--zs-tubiao-jin)", foreground: "var(--zs-wenzi-zhu-se-mian)" },
        card: { DEFAULT: "var(--zs-beijing-biaomian)", foreground: "var(--zs-wenzi-zhuyao)" },
      },
      borderRadius: {
        lg: "var(--zs-yuanjiao)",
        md: "calc(var(--zs-yuanjiao) - 2px)",
        sm: "calc(var(--zs-yuanjiao) - 4px)",
      },
    },
  },
  plugins: [require("tailwindcss-animate")],
};

export default config;
