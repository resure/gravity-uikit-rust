const fs = require('node:fs/promises');
const http = require('node:http');
const path = require('node:path');
const {chromium} = require('playwright');

const repository = path.resolve(__dirname, '..');
const normalize = (title) => title.toLowerCase().replace(/[^a-z0-9]/g, '');

function nativeSection(entry, sections) {
    const parts = entry.title.split('/');
    let title = parts.at(-1);
    if (entry.title === 'Legacy/List/Item') title = 'List / Item';
    if (title === 'Drag and drop integrations') title = 'List';
    const matches = sections.filter(([, , , name]) => normalize(name) === normalize(title));
    const groupMatches = matches.filter(([, , group]) => parts.slice(0, -1).includes(group));
    const candidates = groupMatches.length ? groupMatches : matches;
    if (candidates.length !== 1) throw new Error(`No unique native component page for ${entry.id}`);
    return candidates[0][1];
}

async function docsRegistry(directory) {
    const index = JSON.parse(await fs.readFile(path.join(directory, 'index.json'), 'utf8'));
    const source = await fs.readFile(path.join(repository, 'crates/gallery/src/sections/mod.rs'), 'utf8');
    const sections = [...source.matchAll(/SectionInfo \{\s*id: "([^"]+)",\s*group: "([^"]+)",\s*title: "([^"]+)"/g)];
    const entries = Object.values(index.entries);
    const routes = new Map();
    const pages = [];
    const mapped = new Set();
    for (const entry of entries) {
        if (entry.type === 'story') {
            const section = nativeSection(entry, sections);
            const example = entry.id.slice(entry.id.indexOf('--') + 2);
            routes.set(entry.id, {section, example});
            continue;
        }
        if (entry.type !== 'docs' || entry.name !== 'Docs' || entry.id === 'branding-overview--docs') continue;
        const section = nativeSection(entry, sections);
        if (mapped.has(section)) throw new Error(`Duplicate native component page for ${entry.id}`);
        mapped.add(section);
        routes.set(entry.id, {section});
        const prefix = entry.id.split('--')[0] + '--';
        const stories = entries
            .filter((item) => item.type === 'story' && item.id.startsWith(prefix))
            .map((item) => item.id.slice(prefix.length));
        pages.push({entry: entry.id, section, prefix, stories});
    }
    return {pages, routes};
}

async function serve(directory) {
    const types = {
        '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css',
        '.json': 'application/json', '.svg': 'image/svg+xml', '.woff2': 'font/woff2',
    };
    const server = http.createServer(async (request, response) => {
        try {
            const relative = decodeURIComponent(new URL(request.url, 'http://localhost').pathname).slice(1);
            const file = path.resolve(directory, relative);
            if (!file.startsWith(directory + path.sep)) {
                response.writeHead(404).end();
                return;
            }
            response.setHeader('Content-Type', types[path.extname(file)] ?? 'application/octet-stream');
            response.end(await fs.readFile(file));
        } catch {
            response.writeHead(404).end();
        }
    });
    await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
    return server;
}

async function extract(node, {prefix, section, stories}) {
    const blocks = [];
    const unsupported = [];
    const previews = new Map();
    const expected = `story--${prefix}`;

    await document.fonts.ready;
    for (const preview of node.querySelectorAll('.sbdocs-preview')) {
        const content = preview.querySelector('.sb-story[id^="story--"]');
        const story = content?.id;
        const id = story?.startsWith(expected) && story.slice(expected.length);
        if (!id || !stories.includes(id)) {
            unsupported.push(`unmapped preview ${story ?? ''}`.trimEnd());
            continue;
        }
        const block = {kind: 'story', id};
        const canvas = preview.querySelector('.docs-story');
        if (canvas && getComputedStyle(canvas).justifyContent === 'center') block.centered = true;
        const decoration = content.parentElement.getBoundingClientRect();
        const bounds = content.getBoundingClientRect();
        const extraTop = Math.round(bounds.top - decoration.top) - 8;
        const extraBottom = Math.round(decoration.bottom - bounds.bottom) - 8;
        if (extraTop > 0) block.extra_top = extraTop;
        if (extraBottom > 0) block.extra_bottom = extraBottom;
        previews.set(preview, block);
    }

    function runs(element, ignored = []) {
        const output = [];
        function visit(child, style) {
            if (child.nodeType === Node.TEXT_NODE) {
                let text = child.textContent.replace(/[\t\n\r\f ]+/g, ' ');
                if (!output.length || /\s$/.test(output.at(-1).text)) {
                    text = text.replace(/^ +/, '');
                }
                if (text) output.push({text, ...style});
                return;
            }
            if (child.nodeType !== Node.ELEMENT_NODE || ignored.includes(child.tagName) || child.hidden) return;
            if (child.matches('pre,.docblock-source')) return;
            switch (child.tagName) {
                case 'A': {
                    const href = child.getAttribute('href');
                    if (href) style = {...style, href};
                    break;
                }
                case 'B': case 'STRONG': style = {...style, bold: true}; break;
                case 'I': case 'EM': style = {...style, italic: true}; break;
                case 'CODE': style = {...style, code: true}; break;
                case 'BR': output.push({text: '\n', ...style}); return;
                case 'IMG': case 'SVG': case 'SCRIPT': case 'STYLE': return;
            }
            for (const item of child.childNodes) visit(item, style);
        }
        for (const child of element.childNodes) visit(child, {});
        if (output.length) {
            output.at(-1).text = output.at(-1).text.trimEnd();
            if (!output.at(-1).text) output.pop();
        }
        return output;
    }

    function images(element) {
        for (const image of element.querySelectorAll('img')) {
            blocks.push({kind: 'image', src: image.getAttribute('src'), alt: image.alt});
        }
    }

    function pushRuns(kind, element, attributes) {
        const content = runs(element);
        if (section === 'select') {
            const start = content.findIndex((run) => run.text === ' child takes a string unless its type is named: ');
            if (start !== -1 && content[start + 3]?.text === ' or a typed ') {
                content.splice(start, 2, {text: ' child takes a string unless it specifies a different value type. The Select infers its type from '});
                content.splice(start + 2, 1, {text: ' or a typed '}, {text: 'onUpdate', code: true}, {text: ' callback'});
            }
        }
        if (content.length) blocks.push({kind, ...attributes, runs: content});
        images(element);
    }

    function list(element, depth = 0) {
        const ordered = element.tagName === 'OL';
        let ordinal = ordered ? element.start : 1;
        let start = ordinal;
        let items = [];
        function flush() {
            if (!items.length) return;
            blocks.push({kind: 'list', ordered, ...(depth ? {depth} : {}),
                ...(ordered && start !== 1 ? {start} : {}), items});
            start = ordinal;
            items = [];
        }
        for (const item of element.children) {
            if (item.tagName !== 'LI') continue;
            if (ordered && item.hasAttribute('value') && item.value !== ordinal) {
                flush();
                start = ordinal = item.value;
            }
            items.push(runs(item, ['UL', 'OL']));
            ordinal++;
            const nested = item.querySelectorAll(':scope > ul,:scope > ol');
            if (nested.length) {
                flush();
                for (const child of nested) list(child, depth + 1);
            }
        }
        flush();
    }

    function visit(element) {
        if (element.hidden || element.getAttribute('aria-hidden') === 'true') return;
        if (element.matches('pre,.docblock-source,.sbdocs-preview-actions,.sb-anchor')) return;
        if (element.classList.contains('sbdocs-preview')) {
            const block = previews.get(element);
            if (block) blocks.push(block);
            return;
        }
        const tag = element.tagName;
        if (/^H[1-6]$/.test(tag)) {
            pushRuns('heading', element, {level: Number(tag[1]), ...(element.id ? {anchor: element.id} : {})});
        } else if (tag === 'P' || tag === 'BLOCKQUOTE') {
            pushRuns(tag === 'P' ? 'paragraph' : 'quote', element);
        } else if (tag === 'UL' || tag === 'OL') {
            list(element);
            images(element);
        } else if (tag === 'TABLE') {
            const rows = [...element.rows].map((row) => [...row.cells]);
            const align = rows.map((cells) => cells.map((cell) => {
                const value = getComputedStyle(cell).textAlign.replace(/^-(webkit|moz)-/, '');
                return ['left', 'right', 'center', 'start', 'end'].includes(value) ? value : 'start';
            }));
            blocks.push({kind: 'table', rows: rows.map((cells) => cells.map((cell) => runs(cell))), align});
            images(element);
        } else if (tag === 'HR') {
            blocks.push({kind: 'rule'});
        } else if (tag === 'IMG') {
            blocks.push({kind: 'image', src: element.getAttribute('src'), alt: element.alt});
        } else {
            if (!['DIV','SECTION','ARTICLE','SPAN'].includes(tag)) unsupported.push(tag);
            if (element.children.length) {
                for (const child of element.children) visit(child);
            } else {
                pushRuns('paragraph', element);
            }
        }
    }

    for (const element of node.children) visit(element);
    return {blocks, unsupported};
}

async function main() {
    const [build, output = path.join(repository, 'assets/gravity/uikit-docs.json'), ...sections] = process.argv.slice(2);
    if (!build) throw new Error('Usage: node scripts/export_storybook_docs.cjs <storybook-static> [output] [section...]');
    const directory = path.resolve(build);
    const {pages, routes} = await docsRegistry(directory);
    const selected = pages.filter((route) => !sections.length || sections.includes(route.section));
    const server = await serve(directory);
    try {
        const origin = `http://127.0.0.1:${server.address().port}`;
        const browser = await chromium.launch({headless: true, chromiumSandbox: true, executablePath: process.env.GRAVITY_CHROMIUM});
        try {
            const results = new Map();
            const queue = selected.slice();
            async function collect() {
                const page = await browser.newPage();
                await page.route('**/*', (route) => route.request().url().startsWith(origin + '/') ? route.continue() : route.abort());
                for (let route; (route = queue.shift());) {
                    await page.goto(`${origin}/iframe.html?id=${route.entry}&viewMode=docs`, {waitUntil: 'domcontentloaded'});
                    const content = page.locator('#storybook-docs .sbdocs-content');
                    try {
                        await content.waitFor({timeout: 10000});
                    } catch (error) {
                        throw new Error(`Could not load ${route.entry}`, {cause: error});
                    }
                    const {blocks, unsupported} = await content.evaluate(extract, route);
                    if (!blocks.length) throw new Error(`Empty documentation for ${route.entry}`);
                    if (unsupported.length) process.stderr.write(`${route.entry}: ${[...new Set(unsupported)].join(', ')}\n`);
                    results.set(route.section, blocks);
                }
                await page.close();
            }
            await Promise.all([collect(), collect(), collect()]);
            const docs = selected.map(({section}) => {
                const blocks = results.get(section).map((block) => `    ${JSON.stringify(block)}`).join(',\n');
                return `  ${JSON.stringify(section)}: [\n${blocks}\n  ]`;
            });
            const temporary = `${output}.${process.pid}.tmp`;
            await fs.writeFile(temporary, `{\n${docs.join(',\n')}\n}\n`);
            await fs.rename(temporary, output);
            const routesFile = path.join(path.dirname(output), 'uikit-doc-routes.json');
            const routesTemporary = `${routesFile}.${process.pid}.tmp`;
            const lines = [...routes].map(([id, route]) => `  ${JSON.stringify(id)}: ${JSON.stringify(route)}`);
            await fs.writeFile(routesTemporary, `{\n${lines.join(',\n')}\n}\n`);
            await fs.rename(routesTemporary, routesFile);
            process.stderr.write(`Exported ${selected.length} component docs pages and ${routes.size} native routes.\n`);
        } finally {
            await browser.close();
        }
    } finally {
        await new Promise((resolve) => server.close(resolve));
    }
}

main().catch((error) => { console.error(error); process.exitCode = 1; });
