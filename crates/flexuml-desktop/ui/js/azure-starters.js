import { cloudIcon } from "./cloud-icons.js";

export const azureStarters = {
  events: {
    title: "Azure event processing",
    boundary: "Azure region",
    services: [
      ["Azure Event Hubs", "event-hubs"],
      ["Azure Functions", "azure-functions"],
      ["Azure Cosmos DB", "cosmos-db"],
    ],
    flows: ["Streams events", "Writes projections"],
  },
  web: {
    title: "Azure web application",
    boundary: "Azure workload",
    services: [
      ["Azure Front Door", "front-door"],
      ["Azure App Service", "app-service"],
      ["Azure SQL Database", "sql-database"],
    ],
    flows: ["Routes HTTPS", "Reads and writes data"],
  },
  network: {
    title: "Azure hub-and-spoke network",
    boundary: "Azure subscription",
    services: [
      ["Azure Virtual Network (Hub)", "virtual-network"],
      ["Azure Firewall", "azure-firewall"],
      ["Azure Virtual Network (Spoke)", "virtual-network"],
    ],
    flows: ["Routes traffic", "Forwards inspected traffic"],
  },
};

export function applyAzureStarter(diagram, starter) {
  const elements = [{
    id: "azure-boundary", kind: "graph_group", name: starter.boundary,
    x: 40, y: 40, width: 940, height: 245,
  }];
  starter.services.forEach(([name, service], index) => {
    const icon = `azure-service-${service}`;
    const svg = cloudIcon(icon)?.svg;
    elements.push({
      id: `azure-service-${index + 1}`, kind: "cloud_service", name, parent: "azure-boundary",
      x: 90 + index * 320, y: 120, width: 200, height: 100,
      props: svg ? { icon, iconSvg: svg } : { icon },
    });
  });
  const relationships = starter.flows.map((label, index) => ({
    id: `flow-${index + 1}`, kind: "graph_edge", from: elements[index + 1].id,
    to: elements[index + 2].id, label,
  }));
  return { ...diagram, elements, relationships };
}
