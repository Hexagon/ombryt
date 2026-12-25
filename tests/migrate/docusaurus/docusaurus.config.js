export default {
  title: "Docu",
  url: "https://example.org",
  baseUrl: "/",
  presets: [
    [
      "classic",
      {
        blog: { routeBasePath: "news" },
        docs: {
          // routeBasePath: "/",
          sidebarPath: "./sidebars.js",
        },
      },
    ],
  ],
  plugins: [
    [
      "@docusaurus/plugin-client-redirects",
      {
        redirects: [
          { to: "/docs/guide/use", from: ["/docs/usage", "/use.html"] },
          // { from: "/not/this", to: "/docs/intro" },
          { from: "/start", to: "/docs/intro" },
        ],
      },
    ],
  ],
};
