#!/usr/bin/env node
// Print computed styles of elements in a Gravity UI Storybook story.
//
// This is the authoritative way to resolve styling questions that the SCSS does not make
// obvious (composited colours, pseudo-element borders/radii, exact metrics, flex gaps).
//
// Usage:
//   NODE_PATH=../uikit/node_modules node scripts/reference_styles.cjs \
//       <story-id> <light|dark> '<css-selector>' ['<css-selector>' ...]
//
// Example:
//   NODE_PATH=../uikit/node_modules node scripts/reference_styles.cjs \
//       components-inputs-button--view light '.g-button_view_action' '.g-button__icon'
//
// The Storybook must be running: `cd ../uikit && npm run start` (http://localhost:7007).
"use strict";

const fs = require("fs");
const path = require("path");
const { chromium } = require("playwright");

const STORYBOOK = process.env.STORYBOOK_URL || "http://localhost:7007";

const STYLE_KEYS = [
    "display",
    "position",
    "width",
    "height",
    "minWidth",
    "minHeight",
    "maxWidth",
    "maxHeight",
    "padding",
    "margin",
    "gap",
    "color",
    "backgroundColor",
    "backgroundImage",
    "border",
    "borderTop",
    "borderRight",
    "borderBottom",
    "borderLeft",
    "borderRadius",
    "borderTopLeftRadius",
    "borderTopRightRadius",
    "borderBottomLeftRadius",
    "borderBottomRightRadius",
    "boxShadow",
    "outline",
    "outlineOffset",
    "fontFamily",
    "fontSize",
    "fontWeight",
    "fontStyle",
    "lineHeight",
    "letterSpacing",
    "textAlign",
    "opacity",
    "transform",
    "flexDirection",
    "flexShrink",
    "alignItems",
    "justifyContent",
    "cursor",
    "zIndex",
    "verticalAlign",
];

function pick(style) {
    const out = {};
    for (const key of STYLE_KEYS) {
        const value = style[key];
        if (value !== undefined && value !== "" && value !== "none" && value !== "normal" && value !== "auto") {
            out[key] = value;
        }
    }
    return out;
}

function findExecutable() {
    const cacheDir = path.join(process.env.HOME || "", "Library/Caches/ms-playwright");
    try {
        const entries = fs.readdirSync(cacheDir).sort();
        for (const entry of entries.reverse()) {
            if (entry.startsWith("chromium_headless_shell-")) {
                const candidate = path.join(
                    cacheDir,
                    entry,
                    "chrome-headless-shell-mac-arm64",
                    "chrome-headless-shell",
                );
                if (fs.existsSync(candidate)) return candidate;
            }
        }
    } catch {
        // fall through to Playwright's own resolution
    }
    return undefined;
}

async function main() {
    const [storyId, theme = "light", ...selectors] = process.argv.slice(2);
    if (!storyId || selectors.length === 0) {
        console.error(
            "usage: reference_styles.cjs <story-id> <light|dark> <css-selector> [css-selector...]",
        );
        process.exit(2);
    }

    const executablePath = findExecutable();
    const browser = await chromium.launch(executablePath ? { executablePath } : {});
    const page = await browser.newPage({
        viewport: { width: 1600, height: 1000 },
        deviceScaleFactor: 2,
        colorScheme: theme === "dark" ? "dark" : "light",
    });
    const globals = `theme:${theme};lang:en;direction:ltr;platform:desktop`;
    await page.goto(
        `${STORYBOOK}/iframe.html?id=${encodeURIComponent(storyId)}&globals=${globals}&viewMode=story`,
        { waitUntil: "networkidle" },
    );
    await page.waitForSelector("#storybook-root", { timeout: 30_000 });
    await page.waitForTimeout(400);

    const result = await page.evaluate(
        ({ selectors, pickSource, styleKeys }) => {
            const STYLE_KEYS = styleKeys;
            const pick = eval(`(${pickSource})`);
            const describe = (el) => {
                const style = getComputedStyle(el);
                const entry = {
                    tag: el.tagName.toLowerCase(),
                    class: el.className && el.className.baseVal !== undefined ? el.className.baseVal : el.className,
                    text: (el.textContent || "").trim().slice(0, 40),
                    rect: (() => {
                        const r = el.getBoundingClientRect();
                        return { x: r.x, y: r.y, width: r.width, height: r.height };
                    })(),
                    style: pick(style),
                    before: pick(getComputedStyle(el, "::before")),
                    after: pick(getComputedStyle(el, "::after")),
                };
                return entry;
            };
            const output = {};
            for (const selector of selectors) {
                output[selector] = [...document.querySelectorAll(selector)]
                    .slice(0, 6)
                    .map(describe);
            }
            return output;
        },
        { selectors, pickSource: pick.toString(), styleKeys: STYLE_KEYS },
    );

    console.log(JSON.stringify(result, null, 2));
    await browser.close();
}

main().catch((error) => {
    console.error(error);
    process.exit(1);
});
