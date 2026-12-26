---
flexuml: 1
type: cloud-architecture
title: Event Driven Architecture in Multicloud
---

# Event Driven Architecture in Multicloud

```flexuml
id: imported-drawio
elements:
- id: cell-1
  kind: cloud_service
  name: Event Driven Architecture in Multi-Cloud
  x: 862.0
  y: 75.0
  width: 383.0
  height: 39.0
- id: cell-2
  kind: graph_group
  name: 'AWS Cloud - Region: EU Frankfurt (eu-central-1)'
  x: 329.5
  y: 144.5
  width: 1875.0
  height: 795.5
  color: '#0ea5e9'
- id: cell-3
  kind: cloud_service
  name: ''
  x: 331.0
  y: 146.0
  width: 66.0
  height: 66.0
  parent: cell-2
- id: cell-6
  kind: cloud_service
  name: API Gateway REST
  x: 441.0
  y: 482.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-api-gateway
- id: cell-9
  kind: cloud_service
  name: ''
  x: 735.0
  y: 482.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-lambda
- id: cell-12
  kind: cloud_label
  name: Order Acknowledgment Microservice
  x: 613.0
  y: 582.25
  width: 220.0
  height: 47.0
  parent: cell-2
- id: cell-13
  kind: cloud_service
  name: Order Table
  x: 735.0
  y: 752.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-dynamodb
- id: cell-16
  kind: cloud_service
  name: Amazon SNS
  x: 1079.0
  y: 482.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-sns
- id: cell-19
  kind: cloud_service
  name: ''
  x: 932.0
  y: 534.0
  width: 70.0
  height: 70.0
  parent: cell-2
- id: cell-24
  kind: cloud_service
  name: ''
  x: 1095.0
  y: 656.0
  width: 66.0
  height: 62.0
  color: '#2C3E50'
  parent: cell-2
- id: cell-25
  kind: cloud_service
  name: Amazon SQS
  x: 1344.0
  y: 295.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-sqs
- id: cell-28
  kind: cloud_service
  name: AWS SQS Queue
  x: 1601.0
  y: 295.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-sqs
- id: cell-31
  kind: cloud_service
  name: ''
  x: 1827.0
  y: 295.0
  width: 92.0
  height: 92.0
  parent: cell-2
- id: cell-36
  kind: cloud_service
  name: Notification
  x: 2056.0
  y: 295.0
  width: 92.0
  height: 92.0
  parent: cell-2
- id: cell-39
  kind: cloud_label
  name: ''
  x: 1251.0
  y: 350.5
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-40
  kind: cloud_label
  name: ''
  x: 1548.5
  y: 334.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-41
  kind: cloud_label
  name: ''
  x: 1722.0
  y: 334.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-42
  kind: cloud_label
  name: ''
  x: 1949.0
  y: 334.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-43
  kind: cloud_service
  name: Amazon SQS
  x: 1344.0
  y: 482.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-sqs
- id: cell-46
  kind: cloud_service
  name: AWS SQS Queue
  x: 1601.0
  y: 482.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-sqs
- id: cell-49
  kind: cloud_service
  name: ''
  x: 1827.0
  y: 482.0
  width: 92.0
  height: 92.0
  parent: cell-2
- id: cell-54
  kind: cloud_service
  name: Inventory
  x: 2056.0
  y: 482.0
  width: 92.0
  height: 92.0
  parent: cell-2
- id: cell-57
  kind: cloud_label
  name: ''
  x: 1290.0
  y: 521.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-58
  kind: cloud_label
  name: ''
  x: 1548.5
  y: 521.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-59
  kind: cloud_label
  name: ''
  x: 1722.0
  y: 521.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-60
  kind: cloud_label
  name: ''
  x: 1949.0
  y: 521.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-61
  kind: cloud_service
  name: Amazon SQS
  x: 1344.0
  y: 666.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-sqs
- id: cell-64
  kind: cloud_service
  name: AWS SQS Queue
  x: 1601.0
  y: 666.0
  width: 92.0
  height: 92.0
  parent: cell-2
  props:
    icon: aws-sqs
- id: cell-67
  kind: cloud_service
  name: ''
  x: 1827.0
  y: 666.0
  width: 92.0
  height: 92.0
  parent: cell-2
- id: cell-72
  kind: cloud_service
  name: Shipment
  x: 2056.0
  y: 666.0
  width: 92.0
  height: 92.0
  parent: cell-2
- id: cell-75
  kind: cloud_label
  name: ''
  x: 1251.0
  y: 689.5
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-76
  kind: cloud_label
  name: ''
  x: 1548.5
  y: 705.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-77
  kind: cloud_label
  name: ''
  x: 1722.0
  y: 705.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-78
  kind: cloud_label
  name: ''
  x: 1949.0
  y: 705.88
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-79
  kind: cloud_label
  name: EventType= poll-Based
  x: 1788.0
  y: 225.25
  width: 130.0
  height: 47.0
  parent: cell-2
- id: cell-80
  kind: cloud_label
  name: EventType= poll-Based
  x: 1788.0
  y: 414.25
  width: 130.0
  height: 47.0
  parent: cell-2
- id: cell-81
  kind: cloud_label
  name: EventType= poll-Based
  x: 1799.0
  y: 600.75
  width: 130.0
  height: 47.0
  parent: cell-2
- id: cell-82
  kind: cloud_label
  name: ''
  x: 693.5
  y: 521.9
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-83
  kind: cloud_label
  name: ''
  x: 1004.0
  y: 521.9
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-84
  kind: cloud_label
  name: ''
  x: 773.0
  y: 697.5
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-2
  props:
    shape: dot
- id: cell-85
  kind: cloud_label
  name: HTTP Call
  x: 332.0
  y: 453.75
  width: 60.0
  height: 47.0
  parent: cell-2
- id: cell-86
  kind: cloud_label
  name: Publish message
  x: 903.0
  y: 453.75
  width: 120.0
  height: 47.0
  parent: cell-2
- id: cell-87
  kind: graph_group
  name: 'Azure Cloud - Region: EU Milan (Italy North)'
  x: 718.0
  y: 987.5
  width: 1166.0
  height: 548.5
  color: '#f59e0b'
- id: cell-88
  kind: cloud_service
  name: ''
  x: 817.0
  y: 1044.0
  width: 92.0
  height: 92.0
  parent: cell-87
  props:
    icon: azure-event-hubs
- id: cell-92
  kind: cloud_service
  name: Function Apps
  x: 1061.0
  y: 1044.0
  width: 92.0
  height: 92.0
  parent: cell-87
  props:
    icon: azure-functions
- id: cell-95
  kind: cloud_service
  name: Cosmos DB
  x: 1520.0
  y: 1044.0
  width: 92.0
  height: 92.0
  parent: cell-87
  props:
    icon: azure-cosmos-db
- id: cell-98
  kind: cloud_service
  name: ''
  x: 1510.0
  y: 1275.0
  width: 120.0
  height: 105.0
  parent: cell-87
- id: cell-99
  kind: cloud_label
  name: Event Hubs
  x: 775.0
  y: 1143.75
  width: 120.0
  height: 23.5
  parent: cell-87
- id: cell-100
  kind: cloud_label
  name: ''
  x: 1011.5
  y: 1083.0
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-87
  props:
    shape: dot
- id: cell-101
  kind: cloud_label
  name: ''
  x: 1412.0
  y: 1083.0
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-87
  props:
    shape: dot
- id: cell-102
  kind: cloud_label
  name: ''
  x: 1276.5
  y: 1318.5
  width: 15.0
  height: 15.0
  color: '#555555'
  parent: cell-87
  props:
    shape: dot
- id: cell-103
  kind: cloud_label
  name: Write
  x: 1248.0
  y: 1052.25
  width: 100.0
  height: 23.5
  parent: cell-87
- id: cell-104
  kind: cloud_label
  name: Dead Letter Messages
  x: 1120.5
  y: 1338.25
  width: 260.0
  height: 23.5
  parent: cell-87
- id: cell-105
  kind: cloud_service
  name: Client Application
  x: 110.0
  y: 482.0
  width: 92.0
  height: 92.0
  props:
    icon: client
- id: cell-108
  kind: cloud_label
  name: ''
  x: 368.5
  y: 521.9
  width: 15.0
  height: 15.0
  color: '#555555'
  props:
    shape: dot
- id: cell-109
  kind: cloud_service
  name: ''
  x: 439.5
  y: 1036.7
  width: 128.0
  height: 119.0
  color: '#22333F'
- id: cell-110
  kind: cloud_label
  name: ''
  x: 745.0
  y: 1083.0
  width: 15.0
  height: 15.0
  color: '#555555'
  props:
    shape: dot
- id: cell-111
  kind: cloud_label
  name: Events
  x: 597.0
  y: 1046.75
  width: 100.0
  height: 23.5
- id: cell-112
  kind: cloud_label
  name: CI/CD
  x: 2064.0
  y: 968.25
  width: 80.0
  height: 23.5
- id: cell-113
  kind: cloud_label
  name: End-to-end Monitoring
  x: 1899.5
  y: 1233.75
  width: 140.0
  height: 47.0
- id: cell-114
  kind: cloud_service
  name: Monitoring
  x: 1943.0
  y: 1367.0
  width: 92.0
  height: 92.0
  props:
    icon: azure-monitor
- id: cell-117
  kind: cloud_service
  name: ''
  x: 1928.0
  y: 986.5
  width: 106.0
  height: 106.5
relationships:
- id: flow-1
  kind: graph_edge
  from: cell-16
  to: cell-25
  waypoints:
  - x: 1258.0
    y: 529.4
  - x: 1258.0
    y: 342.38
  color: '#808080'
  props:
    style: dashed
- id: flow-2
  kind: graph_edge
  from: cell-25
  to: cell-28
  color: '#808080'
  props:
    style: dashed
- id: flow-3
  kind: graph_edge
  from: cell-31
  to: cell-28
  color: '#808080'
  props:
    style: dashed
- id: flow-4
  kind: graph_edge
  from: cell-36
  to: cell-31
  color: '#808080'
  props:
    style: dashed
- id: flow-5
  kind: graph_edge
  from: cell-16
  to: cell-43
  color: '#808080'
  props:
    style: dashed
- id: flow-6
  kind: graph_edge
  from: cell-43
  to: cell-46
  color: '#808080'
  props:
    style: dashed
- id: flow-7
  kind: graph_edge
  from: cell-49
  to: cell-46
  color: '#808080'
  props:
    style: dashed
- id: flow-8
  kind: graph_edge
  from: cell-54
  to: cell-49
  color: '#808080'
  props:
    style: dashed
- id: flow-9
  kind: graph_edge
  from: cell-16
  to: cell-61
  waypoints:
  - x: 1258.0
    y: 529.4
  - x: 1258.0
    y: 713.38
  color: '#808080'
  props:
    style: dashed
- id: flow-10
  kind: graph_edge
  from: cell-61
  to: cell-64
  color: '#808080'
  props:
    style: dashed
- id: flow-11
  kind: graph_edge
  from: cell-67
  to: cell-64
  color: '#808080'
  props:
    style: dashed
- id: flow-12
  kind: graph_edge
  from: cell-72
  to: cell-67
  color: '#808080'
  props:
    style: dashed
- id: flow-13
  kind: graph_edge
  from: cell-6
  to: cell-9
  color: '#808080'
  props:
    style: dashed
- id: flow-14
  kind: graph_edge
  from: cell-9
  to: cell-16
  color: '#808080'
  props:
    style: dashed
- id: flow-15
  kind: graph_edge
  from: cell-12
  to: cell-13
  color: '#808080'
  props:
    style: dashed
- id: flow-16
  kind: graph_edge
  from: cell-88
  to: cell-92
  color: '#808080'
  props:
    style: dashed
- id: flow-17
  kind: graph_edge
  from: cell-92
  to: cell-95
  color: '#808080'
  props:
    style: dashed
- id: flow-18
  kind: graph_edge
  from: cell-99
  to: cell-98
  waypoints:
  - x: 863.5
    y: 1326.0
  color: '#808080'
  props:
    style: dashed
- id: flow-19
  kind: graph_edge
  from: cell-105
  to: cell-6
  color: '#808080'
  props:
    style: dashed
- id: flow-20
  kind: graph_edge
  from: cell-109
  to: cell-88
  color: '#808080'
  props:
    style: dashed
```
