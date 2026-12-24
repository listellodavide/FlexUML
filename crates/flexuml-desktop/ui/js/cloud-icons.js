let catalog = [];

export async function loadCloudIcons() {
  const response = await fetch(new URL("../assets/cloud-icons.json", import.meta.url));
  if (!response.ok) throw new Error(`Cloud icon catalog returned ${response.status}`);
  catalog = await response.json();
}

export function cloudIcon(id) {
  return catalog.find((item) => item.id === id);
}

export function searchCloudIcons(query) {
  const words = query.toLowerCase().trim().split(/\s+/);
  return catalog.filter((item) => {
    const label = `${item.category} ${item.label} ${item.aliases}`.toLowerCase();
    return words.every((word) => label.includes(word));
  });
}

export function cloudIconMarkup(id, size) {
  const item = cloudIcon(id) || cloudIcon("service");
  if (!item) return "";
  return `<svg width="${size}" height="${size}" viewBox="0 0 24 24" aria-hidden="true"><path d="${item.path}" fill="none" stroke="${item.color}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
}
