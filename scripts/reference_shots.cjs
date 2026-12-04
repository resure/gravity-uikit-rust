#!/usr/bin/env node
// Capture reference screenshots of the real Gravity UI components from a running Storybook.
//
// The Gravity UI repository in `../uikit` serves its Storybook on http://localhost:7007
// (`cd ../uikit && npm run start`). This script opens individual stories in Chromium and saves
// PNGs for side-by-side comparison with the GPUI gallery.
//
// Usage:
//   NODE_PATH=../uikit/node_modules node scripts/reference_shots.cjs OUTDIR light story-id...
//   NODE_PATH=../uikit/node_modules node scripts/reference_shots.cjs OUTDIR dark story-id...
//
// Example:
//   NODE_PATH=../uikit/node_modules node scripts/reference_shots.cjs reference/button light \
//     components-inputs-button--view components-inputs-button--size
"use strict";

const fs = require("fs");
const path = require("path");
const { chromium } = require("playwright");

const STORYBOOK = process.env.STORYBOOK_URL || "http://localhost:7007";

async function main() {
    const [outDir, theme = "light", ...storyIds] = process.argv.slice(2);
    if (!outDir || storyIds.length === 0) {
        console.error(
            "usage: reference_shots.cjs OUTDIR <light|dark> <story-id>...\n" +
                "       (proxy for capture: use --list-stories to print ids)",
        );
        process.exit(2);
    }
    fs.mkdirSync(outDir, { recursive: true });

    // The Gravity UI checkout pins its own Playwright version; when the matching browser build
    // is not installed we fall back to any locally cached Chromium build.
    const cacheDir = path.join(
        process.env.HOME || "",
        "Library/Caches/ms-playwright",
    );
    let executablePath;
    try {
        for (const entry of fs.readdirSync(cacheDir)) {
            if (entry.startsWith("chromium_headless_shell-")) {
                const candidate = path.join(
                    cacheDir,
                    entry,
                    "chrome-headless-shell-mac-arm64",
                    "chrome-headless-shell",
                );
                if (fs.existsSync(candidate)) executablePath = candidate;
            }
        }
    } catch {
        // no cache; let Playwright resolve its own build
    }
    const browser = await chromium.launch(executablePath ? { executablePath } : {});
    const context = await browser.newContext({
        viewport: { width: 1200, height: 900 },
        deviceScaleFactor: 2,
        colorScheme: theme === "dark" ? "dark" : "light",
    });
    const page = await context.newPage();

    for (const storyId of storyIds) {
        const globals = `theme:${theme};lang:en;direction:ltr;platform:desktop`;
        const url = `${STORYBOOK}/iframe.html?id=${encodeURIComponent(
            storyId,
        )}&globals=${globals}&viewMode=story`;
        process.stdout.write(`${storyId} (${theme}) … `);
        await page.goto(url, { waitUntil: "networkidle" });
        // Gravity's stories mount synchronously; wait for the root element to be present.
        await page.waitForSelector("#storybook-root, .g-root", { timeout: 30_000 });
        await page.waitForTimeout(500);
        const file = path.join(outDir, `${storyId}--${theme}.png`);
        await page.screenshot({ path: file, fullPage: true });
        console.log(`-> ${file}`);
    }

    await browser.close();
}

main().catch((error) => {
    console.error(error);
    process.exit(1);
});
