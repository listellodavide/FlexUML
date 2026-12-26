let catalog = [];
let azureIcons = [];

let azureServices = [];
let matchedServices = [];

function iconName(value) {
  return value.toLowerCase().replace(/^azure[ -]/, "").replace(/[^a-z0-9]/g, "");
}

function matchAzureArtwork() {
  const artwork = new Map(azureIcons.map((icon) => [iconName(icon.label), icon.svg]));
  const artworkById = new Map(azureIcons.map((icon) => [icon.id, icon.svg]));
  matchedServices = azureServices.map((service) => {
    const svg = artworkById.get(service.iconId)
      || [service.label, ...service.hints].map((name) => artwork.get(iconName(name))).find(Boolean);
    return { ...service, svg, provider: "Azure", aliases: service.hints.join(" ") };
  });
}

async function loadAsset(name) {
  const response = await fetch(new URL(`../assets/${name}.json`, import.meta.url));
  if (!response.ok) throw new Error(`Icon catalog returned ${response.status}`);
  return response.json();
}

export async function loadCloudIcons(loadAzureIcons) {
  [catalog, azureServices] = await Promise.all([loadAsset("cloud-icons"), loadAsset("azure-services")]);
  try {
    azureIcons = await loadAzureIcons();
  } finally {
    matchAzureArtwork();
  }
}

export function setAzureIcons(icons) {
  azureIcons = icons;
  matchAzureArtwork();
}

export function cloudIcon(id) {
  return matchedServices.find((item) => item.id === id) || azureIcons.find((item) => item.id === id)
    || catalog.find((item) => item.id === id);
}

export function searchCloudIcons(query, provider = "", category = "") {
  const words = query.toLowerCase().trim().split(/\s+/);
  const items = provider === "Azure"
    ? [...matchedServices, ...azureIcons.map((icon) => ({ ...icon, provider: "Azure" }))]
    : catalog;
  return items.filter((item) => {
    const itemProvider = item.provider || item.category;
    const label = `${itemProvider} ${item.category} ${item.label} ${item.aliases || ""}`.toLowerCase();
    return (!provider || provider === itemProvider) && (!category || category === item.category)
      && words.every((word) => label.includes(word));
  });
}

export function cloudIconMarkup(id, size, embeddedSvg) {
  const item = cloudIcon(id) || cloudIcon("service");
  const svg = embeddedSvg || item?.svg;
  // SVG images are loaded in image mode and the URL can contain only base64.
  if (typeof svg === "string" && svg.length <= 131072 && /^[A-Za-z0-9+/]+={0,2}$/.test(svg)) {
    return `<image width="${size}" height="${size}" href="data:image/svg+xml;base64,${svg}" aria-hidden="true"/>`;
  }
  const glyph = item?.path ? item : cloudIcon("service");
  if (!glyph) return "";
  return `<svg width="${size}" height="${size}" viewBox="0 0 24 24" aria-hidden="true"><path d="${glyph.path}" fill="none" stroke="${glyph.color}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
}
