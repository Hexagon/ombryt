import { sidebar } from './sidebar';

const siteUrl = 'https://example.org'

export default {
  title: `Vite${next}`,
  description: "A small site",
  srcExclude: ['**/drafts/*.md'],
  rewrites: {
    'packages/:name/docs/:rest*': 'packages/:name/:rest*'
  },
  sitemap: {
    hostname: siteUrl
  },
  themeConfig: { sidebar }
};
