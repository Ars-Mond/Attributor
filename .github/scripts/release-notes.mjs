// Prints the notes of a GitHub release: a downloads table that links every installer and binary the release holds.
//
// Usage: gh release view <tag> --json isPrerelease,assets | node .github/scripts/release-notes.mjs > notes.md
//
// The release workflows run it once all build jobs have uploaded their files and put its output into the release with `gh release edit --notes-file`.
// Asset names must follow the tauri-action pattern `Attributor-[version]-[platform]-[arch][setup][ext]` that those workflows set.
// Files the table has no place for (signatures, updater archives) are skipped, a cell without files shows a dash, and an architecture without any file gets no row.
// A pre-release gets a warning line above the table.

import {readFileSync} from 'node:fs';

/** Table rows: the label shown and every `[arch]` value tauri-action uses for that architecture, since the value differs between platforms and bundle types. */
const ARCHITECTURES = [
    {id: 'x86-64', label: 'x86-64 (64-bit)', names: ['x64', 'x86_64', 'amd64']},
    {id: 'arm64', label: 'AArch64 (ARM64)', names: ['aarch64', 'arm64']},
];

/**
 * Table columns: the label shown, the `[platform]` value, and the download kinds in display order.
 * A kind's `suffix` is the part of the asset name after `[arch]`; the plain binary has none.
 */
const PLATFORMS = [
    {
        label: 'Windows',
        name: 'windows',
        kinds: [
            {label: 'Installer', suffix: '-setup.exe'},
            {label: 'MSI', suffix: '.msi'},
            {label: 'Portable', suffix: '.exe'},
        ],
    },
    {
        label: 'macOS',
        name: 'darwin',
        kinds: [
            {label: 'DMG', suffix: '.dmg'},
            {label: 'App (tar.gz)', suffix: '.app.tar.gz'},
            {label: 'Binary', suffix: ''},
        ],
    },
    {
        label: 'Linux',
        name: 'linux',
        kinds: [
            {label: 'DEB', suffix: '.deb'},
            {label: 'RPM', suffix: '.rpm'},
            {label: 'AppImage', suffix: '.AppImage'},
            {label: 'Binary', suffix: ''},
        ],
    },
];

const NO_FILES = '—';

// Anchored at the end because `[version]` may itself contain dashes (e.g. `1.7.0-beta.1`).
const ASSET_NAME = /-(windows|darwin|linux)-(x64|x86_64|amd64|aarch64|arm64)((?:-setup)?(?:\.\w+)*)$/;

const linkKey = (platform, architecture, suffix) => `${platform}/${architecture}/${suffix}`;

const release = JSON.parse(readFileSync(0, 'utf8'));

/** Download URLs of the assets that have a place in the table, keyed by `linkKey`. */
const links = new Map();
for (const asset of release.assets ?? []) {
    // An upload that never finished stays in the release in a state other than `uploaded` and has nothing to download.
    if (asset.state && asset.state !== 'uploaded') continue;
    const match = ASSET_NAME.exec(asset.name);
    if (!match) continue;
    const [, platformName, archName, suffix] = match;
    const platform = PLATFORMS.find((p) => p.name === platformName);
    if (!platform.kinds.some((kind) => kind.suffix === suffix)) continue;
    const architecture = ARCHITECTURES.find((a) => a.names.includes(archName));
    links.set(linkKey(platform.name, architecture.id, suffix), asset.url);
}

function cell(platform, architecture) {
    const items = platform.kinds
        .map((kind) => [kind.label, links.get(linkKey(platform.name, architecture.id, kind.suffix))])
        .filter(([, url]) => url)
        .map(([label, url]) => `[${label}](${url})`);
    return items.length > 0 ? items.join(' · ') : NO_FILES;
}

const rows = ARCHITECTURES
    .map((architecture) => ({architecture, cells: PLATFORMS.map((platform) => cell(platform, architecture))}))
    .filter((row) => row.cells.some((c) => c !== NO_FILES));

if (rows.length === 0) {
    console.error('release-notes: the release has no installers or binaries to list');
    process.exit(1);
}

const hasLinuxArm64 = [...links.keys()].some((key) => key.startsWith(linkKey('linux', 'arm64', '')));
const linuxHint = hasLinuxArm64
    ? 'Linux: *DEB* — Ubuntu/Debian, *RPM* — Fedora/openSUSE, *AppImage* — any distro; ARM64 for 64-bit ARM machines (e.g. Raspberry Pi 4/5), x86-64 for Intel/AMD PCs.'
    : 'Linux: *DEB* — Ubuntu/Debian, *RPM* — Fedora/openSUSE, *AppImage* — any distro.';

const lines = [];
if (release.isPrerelease) {
    lines.push('> ⚠️ **Pre-release build — for testing.**', '');
}
lines.push(
    '## Downloads',
    '',
    `| Architecture | ${PLATFORMS.map((p) => p.label).join(' | ')} |`,
    `|---|${PLATFORMS.map(() => '---|').join('')}`,
    ...rows.map((row) => `| ${row.architecture.label} | ${row.cells.join(' | ')} |`),
    '',
    `**Which one?** Windows: *Installer* (or *Portable* — no install). macOS: *DMG*; ARM64 for Apple Silicon (M1 and newer), x86-64 for Intel Macs. ${linuxHint} *Binary* — raw executable, no installer.`,
);

process.stdout.write(`${lines.join('\n')}\n`);
