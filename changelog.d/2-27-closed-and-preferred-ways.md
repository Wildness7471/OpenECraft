- **Closed and preferred ways (roadmap 2.27):** a cable duct can be closed like a routing
  path: nothing is routed along it, on the mounting plate, on the door and in 3D. A duct or
  a path can be preferred: the routing takes a longer way along it, and the wire keeps its
  real length. Routing paths can be drawn on the inside of the door, on the side walls and
  on the mounting planes; they join the ducts there. The set length of a path now counts for
  cables routed in 3D too. Commands: `closed` and `preferred` of `set_panel_item`,
  `preferred` and `face` of `edit_routing_path`, `face` of `add_routing_path`. Versions up
  to 0.1.7 refuse a project that uses one of these.
