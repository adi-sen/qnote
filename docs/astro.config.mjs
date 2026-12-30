// @ts-check

import starlight from "@astrojs/starlight";
import { defineConfig } from "astro/config";
import starlightImageZoom from "starlight-image-zoom";
import starlightThemeNova from "starlight-theme-nova";

// https://astro.build/config
export default defineConfig({
    site: "https://adi-sen.github.io",
    base: "/qnote",
    integrations: [
        starlight({
            plugins: [
                starlightImageZoom(),
                starlightThemeNova({
                    nav: [
                        {
                            label: "Quick start",
                            href: "/qnote/getting-started/",
                        },
                        {
                            label: "GitHub",
                            href: "https://github.com/adi-sen/qnote",
                        },
                    ],
                }),
            ],
            title: "qnote",
            description:
                "A fast, lightweight terminal-based note-taking application written in Rust",
            social: [
                {
                    icon: "github",
                    label: "GitHub",
                    href: "https://github.com/adi-sen/qnote",
                },
            ],
            editLink: {
                baseUrl: "https://github.com/adi-sen/qnote/edit/master/docs/",
            },
            lastUpdated: true,
            tableOfContents: {
                minHeadingLevel: 2,
                maxHeadingLevel: 4,
            },
            favicon: "/favicon.svg",
            titleDelimiter: "·",
            customCss: ["./src/styles/custom.css"],
            head: [
                {
                    tag: "meta",
                    attrs: {
                        property: "og:image",
                        content: "https://adi-sen.github.io/qnote/og.jpg",
                    },
                },
                {
                    tag: "meta",
                    attrs: {
                        name: "twitter:card",
                        content: "summary_large_image",
                    },
                },
            ],
            sidebar: [
                {
                    label: "Getting Started",
                    slug: "getting-started",
                },
                {
                    label: "CLI Guide",
                    slug: "cli",
                },
                {
                    label: "TUI Guide",
                    slug: "tui",
                },
                {
                    label: "Advanced",
                    slug: "advanced",
                },
            ],
            credits: false,
            disable404Route: true,
        }),
    ],
});
