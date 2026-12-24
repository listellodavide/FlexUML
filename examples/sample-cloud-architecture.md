---
flexuml: 1
type: cloud-architecture
title: Order event processing
---

# Order event processing

```flexuml
id: sample-cloud-architecture
elements:
- id: region
  kind: graph_group
  name: AWS Frankfurt
  x: 40.0
  y: 40.0
  width: 529.0
  height: 300.0
- id: orders
  kind: cloud_service
  name: Order queue
  x: 64.0
  y: 84.0
  width: 180.0
  height: 100.0
  parent: region
  props:
    icon: aws-sqs
- id: consumer
  kind: cloud_service
  name: Order consumer
  x: 365.0
  y: 84.0
  width: 180.0
  height: 100.0
  parent: region
  props:
    icon: aws-lambda
relationships:
- id: consume
  kind: graph_edge
  from: orders
  to: consumer
  label: Order events
  waypoints:
  - x: 304.5
    y: 108.0
  props:
    style: dashed
```
