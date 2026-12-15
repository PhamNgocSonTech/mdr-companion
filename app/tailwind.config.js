/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{vue,ts}"],
  theme: {
    extend: {
      colors: {
        accent: {
          DEFAULT: "#10b981",
          hi: "#34d399",
          lo: "#059669",
        },
      },
      fontFamily: {
        sans: ["-apple-system", "SF Pro Text", "Segoe UI Variable", "Segoe UI", "Inter", "system-ui", "sans-serif"],
        mono: ["SF Mono", "JetBrains Mono", "Cascadia Mono", "Consolas", "ui-monospace", "monospace"],
      },
      letterSpacing: {
        display: "-0.02em",
      },
    },
  },
  plugins: [],
};
