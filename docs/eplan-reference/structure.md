# EPLAN structure reference

How EPLAN structures its objects, function definitions, symbols, pages and connection points, collected once so that
the design of OpenECraft's object model, its default numbering scheme ([target-architecture.md](../architecture/README.md))
and the EPLAN importers do not have to look it up again.

| | |
| --- | --- |
| **Sources** | The public EPLAN Platform 2027 API reference and the public EPLAN help (eplan.help), read in November 2026 |
| **Clean room** | Concepts and identifiers only. The numeric values are interface facts, needed to read EPLAN exports. All descriptions are our own words; no EPLAN text, list of definitions or property database is copied ([CONTRIBUTING.md](../../CONTRIBUTING.md)) |
| **Open** | What is not documented yet is listed in [section 12](#12-still-to-document) |

## 1. Function definition levels

A function definition says what a placed symbol is and how EPLAN evaluates it: as a contact in the contact image, a
terminal in the terminal diagram and so on. It is stored in a function definition library and entered into a function
when its symbol is placed. Parts carry function definitions too, which is how device selection finds matching parts.

| Level | Meaning | Where it is visible |
| --- | --- | --- |
| Trade | The discipline: electrical engineering, fluid power, mechanics, process engineering, general | `FunctionDefinition.MainGroup`; trade property of functions, pages and connections |
| Area | A broad field within the trade, such as coils and contacts | `FunctionDefinition.CategoryRegion`; property 20088 |
| Category | The kind of function; it decides the system behaviour | `FunctionDefinition.FunctionCategory` (section 3); property 20115 |
| Group | The basic function within a category, usually by number of connection points | `FunctionDefinition.Group` (an integer); property 20116 |
| Definition | A general or exact function of the group | `FunctionDefinition.Id` (an integer); property 20188 shows "category / group / definition" |

Rules:

- A group usually holds a **general** definition, for example a normally open contact with two connection points, and
  **exact** ones that refine it, for example a power contact. The general one is meant for projects whose parts are
  not chosen yet; on device selection it matches every exact definition of its group. Parts should use exact
  definitions only.
- A definition can have a **variable count of connection points** (`FunctionDefinition.IsCPsCountVariable`), for
  example for black boxes, plugs and PLC boxes.
- Further fields of a definition: its name and description, its base symbol, its connection points, whether it is a
  main function, whether it connects nets, whether it separates signals and whether it is safety relevant.
- Users can define their own function definitions in a function definition library.

## 2. Trades

| Value | Trade |
| --- | --- |
| 0 | Electrical engineering |
| 1 | Fluid power, general; includes hydraulics, pneumatics, cooling and lubrication |
| 2 | Mechanics |
| 3 | Process engineering |
| 99 | General; pages for reports default to it |

Parts carry the trades as separate flags: electrical engineering, fluid power, fluid power undefined, hydraulics,
pneumatics, lubrication, gas engineering, mechanics and process engineering.

## 3. Function categories

The complete `FunctionCategory` enumeration of the 2027 API. The values fall into ranges by trade; the grouping into
areas and the meanings are ours. "OpenECraft area" is the area of the default numbering scheme the category maps to.

### 3.1 Connections and general objects

| Category | Value | Meaning | OpenECraft area |
| --- | --- | --- | --- |
| Invalid | 0 | No category | – |
| Wire | 4 | Connection between connection points | Cables and connections |
| ChangeOverContactHook | 5 | Hook drawn on a change-over contact | Coils and contacts |
| CoilAdditionalTerminal | 6 | Extra terminal on a coil | Coils and contacts |
| MountingPlate | 7 | Mounting plate | Panel layout |
| ArticlePlacement | 8 | Part placed in the panel layout | Panel layout |
| FunctionalFunction | 9 | Function in a functional diagram | General |
| ArticleDefinitionPoint | 10 | Point that defines a part on a connection | Cables and connections |
| FunctionalPlacement | 11 | Placement in a functional view | General |
| OpenConnectionEnd | 15 | Connection end that is not connected | Cables and connections |
| Topology | 21 | Routing point and routing path of the topology | Cables and connections |
| Harness | 22 | Wire harness | Cables and connections |
| CableUnit | 23 | Unit of cores within a cable | Cables and connections |

### 3.2 Electrical engineering

| Category | Value | Meaning | OpenECraft area |
| --- | --- | --- | --- |
| Terminal | 100 | Terminal | Terminals |
| Plug | 101 | Plug or socket pin | Plugs |
| TerminalDefText | 102 | Terminal strip definition | Terminals |
| ConnectorDefText | 103 | Plug definition | Plugs |
| IsolatingTerminal | 104 | Disconnect terminal | Terminals |
| TerminalAccessories | 105 | Accessories of a terminal strip | Terminals |
| Socket | 106 | Socket | Plugs |
| Coil | 200 | Coil | Coils and contacts |
| NoContact | 201 | Normally open contact | Coils and contacts |
| NcContact | 202 | Normally closed contact | Coils and contacts |
| ChangeOverContact | 203 | Change-over contact | Coils and contacts |
| ProtectiveCircuit | 204 | Protective circuit of a coil | Coils and contacts |
| PLCTerminal | 300 | PLC connection point | PLC |
| PLCBox | 301 | PLC box (card or module) | PLC |
| Cable | 400 | Cable | Cables and connections |
| Shielding | 401 | Shield | Cables and connections |
| Antenna | 430 | Antenna | Signal devices |
| SafetyFuse | 500 | Fuse | Protective devices |
| Overload | 501 | Overload relay | Protective devices |
| MotorOverloadSwitch | 502 | Motor protection switch | Protective devices |
| ProtectiveRelais | 503 | Protective relay | Protective devices |
| CurrentCircuitBreaker | 504 | Residual current device | Protective devices |
| VoltageCircuitBreaker | 505 | Protective switch for dangerous voltage | Protective devices |
| CircuitBreaker | 506 | Circuit breaker | Protective devices |
| Discharger | 507 | Surge arrester | Protective devices |
| Switch | 600 | Switch or push button | Switches and push buttons |
| StopSwitch | 601 | Mechanical position switch | Switches and push buttons |
| LightBarrier | 602 | Light barrier | Sensors |
| ProximitySwitch | 603 | Proximity switch | Sensors |
| Sensor | 604 | Sensor | Sensors |
| AnalogSensor | 605 | Analog sensor | Sensors |
| LevelDetector | 606 | Level switch | Sensors |
| Source | 700 | Voltage source | Power supply and converters |
| Generator | 701 | Generator | Power supply and converters |
| Transformer | 800 | Transformer | Power supply and converters |
| Converter | 801 | Converter | Power supply and converters |
| Rectifier | 802 | Rectifier | Power supply and converters |
| SignalLamp | 900 | Signal lamp | Signal devices |
| SignalDeviceAcustic | 901 | Acoustic signal device | Signal devices |
| MeasuringInstrument | 902 | Measuring instrument | Measuring devices |
| MeasuringRecorder | 902 | Measuring recorder; shares its value with the measuring instrument | Measuring devices |
| DataRecorder | 903 | Data recorder | Measuring devices |
| DisplayDevice | 904 | Display | Signal devices |
| Motor | 1000 | Motor | Motors and drives |
| Lamp | 1001 | Lamp | Signal devices |
| Heating | 1002 | Heater | Motors and drives |
| Valve | 1100 | Valve (electrically operated) | Motors and drives |
| Brake | 1101 | Brake | Motors and drives |
| Transmission | 1102 | Clutch | Motors and drives |
| Capacitor | 1201 | Capacitor | Passive components |
| Inductivity | 1202 | Inductor | Passive components |
| Resistor | 1203 | Resistor | Passive components |
| Semiconductor | 1204 | Semiconductor, general | Semiconductors |
| LogicalItem | 1205 | Logic element | Semiconductors |
| Controller | 1206 | Controller | Semiconductors |
| Diode | 1207 | Diode | Semiconductors |
| Transistor | 1208 | Transistor | Semiconductors |
| Coupler | 1209 | Coupler | Semiconductors |
| PiezoElectricCrystal | 1210 | Piezoelectric crystal | Passive components |
| HallGenerator | 1211 | Hall sensor | Sensors |
| Undefined | 1301 | Function without a category | Black boxes and device boxes |
| DeviceEndTerminal | 1302 | Device connection point | Black boxes and device boxes |
| Blackbox | 1303 | Black box | Black boxes and device boxes |
| Busbar | 1304 | Busbar | Cables and connections |
| BusBarDefText | 1305 | Busbar definition | Cables and connections |
| PhaseBar | 1306 | Phase busbar | Cables and connections |
| ElectroDistributor | 1400 | Electrical distributor | Cables and connections |

### 3.3 Fluid power

| Category | Value | Meaning | OpenECraft area |
| --- | --- | --- | --- |
| FixedDisplacementPump | 5000 | Fixed displacement pump | Pumps and compressors |
| VariableDisplacementPumpHYP | 5001 | Variable displacement pump | Pumps and compressors |
| CompressorHYP | 5002 | Compressor | Pumps and compressors |
| LineFilterHYP | 5100 | Line filter | Conditioning |
| ReturnLineFilterHYP | 5101 | Return line filter | Conditioning |
| BreatherFilterHYP | 5102 | Breather filter | Conditioning |
| FluidOperatingElement | 5103 | Operating element | Valves |
| FluidLogicalItem | 5104 | Logic element | Valves |
| FluidController | 5105 | Controller | Valves |
| DirectionalControlValveHYP | 5200 | Directional control valve | Valves |
| PressureControlValveHYP | 5201 | Pressure control valve | Valves |
| CheckValveHYP | 5202 | Check valve | Valves |
| FlowControlValveHYP | 5203 | Flow control valve | Valves |
| PressureIntensifierHYP | 5204 | Pressure intensifier | Valves |
| FluidAccumulator | 5400 | Accumulator | Conditioning |
| FluidFilter | 5401 | Filter | Conditioning |
| FluidSeparator | 5402 | Separator | Conditioning |
| FluidCylinder | 5500 | Cylinder | Actuators |
| FluidMotor | 5501 | Fluid motor | Actuators |
| FluidHeating | 5502 | Heater | Conditioning |
| FluidHeatExchanger | 5503 | Heat exchanger | Conditioning |
| FluidGeneralDevice | 5504 | General device | Actuators |
| FluidOpticalSignalDevice | 5600 | Optical signal device | Measuring and signalling |
| FluidAcousticalSignalDevice | 5601 | Acoustic signal device | Measuring and signalling |
| FluidMeasuringInstrument | 5602 | Measuring instrument | Measuring and signalling |
| FluidDataRecorder | 5603 | Data recorder | Measuring and signalling |
| Packet | 5800 | Packet (of lines) | Lines and connections |
| Distributor | 5900 | Distributor | Lines and connections |
| FluidAccessories | 5901 | Accessories | Lines and connections |
| FluidPlugInConnector | 5902 | Plug-in connector | Lines and connections |
| ControlValve | 5903 | Control valve | Valves |
| UndefinedFluid | 6001 | Fluid function without a category | Black boxes |
| DeviceEndTerminalFluid | 6002 | Fluid device connection point | Black boxes |
| BlackboxFluid | 6003 | Fluid black box | Black boxes |
| SensorFluid | 6100 | Fluid sensor | Measuring and signalling |
| PLCTerminalFluid | 6200 | PLC connection point in fluid diagrams | PLC |
| PLCBoxFluid | 6201 | PLC box in fluid diagrams | PLC |

### 3.4 Process engineering

| Category | Value | Meaning | OpenECraft area |
| --- | --- | --- | --- |
| ProcessVessel | 10000 | Vessel | Vessels and storage |
| ProcessVesselTerminal | 10001 | Connection of a vessel | Vessels and storage |
| ProcessVesselCoating | 10100 | Vessel jacket | Heat transfer |
| ProcessVesselPipeQueue | 10101 | Coil inside a vessel | Heat transfer |
| ProcessHeatExchanger | 10102 | Heat exchanger | Heat transfer |
| ProcessCooler | 10103 | Cooler | Heat transfer |
| ProcessSteamBoiler | 10104 | Steam boiler | Heat transfer |
| ProcessEvaporator | 10105 | Evaporator | Heat transfer |
| ProcessOven | 10106 | Furnace | Heat transfer |
| ProcesDryer | 10107 | Dryer (spelled so in the API) | Heat transfer |
| ProcessFilter | 10200 | Filter | Separation |
| ProcessSeparator | 10201 | Separator | Separation |
| ProcessSieve | 10202 | Sieve | Separation |
| ProcessMixer | 10400 | Mixer | Mixing |
| ProcessStirer | 10401 | Stirrer | Mixing |
| ProcessKneader | 10402 | Kneader | Mixing |
| ProcessPump | 10500 | Pump | Pumps and compressors |
| ProcessCompressor | 10501 | Compressor | Pumps and compressors |
| ProcessIncreaser | 10502 | Booster | Pumps and compressors |
| ProcessVacuumPump | 10503 | Vacuum pump | Pumps and compressors |
| ProcessVentilator | 10504 | Fan | Pumps and compressors |
| ProcessHoister | 10600 | Hoist | Conveying |
| ProcessConveyor | 10601 | Conveyor | Conveying |
| ProcessTransporter | 10602 | Transport device | Conveying |
| ProcessScales | 10700 | Scales | Measuring |
| ProcessMeasuring | 10701 | Measuring point | Measuring |
| ProcessMainEngine | 10800 | Drive engine | Drives |
| ProcessLockArmature | 10900 | Shut-off valve | Valves and fittings |
| ProcessThreeWayArmature | 10901 | Three-way valve | Valves and fittings |
| ProcessBackStrokeArmature | 10902 | Non-return valve | Valves and fittings |
| ProcessSafetyControlValve | 10903 | Safety valve | Valves and fittings |
| ProcessControlFitting | 10904 | Control valve | Valves and fittings |
| ProcessFourWayFitting | 10905 | Four-way valve | Valves and fittings |
| ProcessPiping | 11000 | Piping | Piping |
| ProcessShredder | 11100 | Shredder | Size reduction and forming |
| ProcessForm | 11101 | Forming machine | Size reduction and forming |
| ProcessAllocator | 11102 | Feeder | Size reduction and forming |
| ProcessSifter | 11103 | Classifier | Separation |
| ProcessSorter | 11104 | Sorter | Separation |
| ProcessCentrifuge | 11200 | Centrifuge | Separation |
| ProcessSpinExtractor | 11201 | Spin extractor | Separation |
| ProcessStorage | 11300 | Storage | Vessels and storage |
| ProcessChimney | 11301 | Chimney | Miscellaneous |
| ProcessElectrolysisCell | 11302 | Electrolysis cell | Miscellaneous |
| ProcessExtractorHood | 11303 | Extractor hood | Miscellaneous |
| ProcessMisc | 11304 | Other process equipment | Miscellaneous |
| ProcessDeviceConnectionPoint | 11305 | Process device connection point | Black boxes |
| ProcessBlackBox | 11306 | Process black box | Black boxes |
| DistributorOrConnector | 11400 | Distributor or connector | Piping |
| Accessories | 11401 | Accessories | Piping |

### 3.5 Mechanics and panel layout

| Category | Value | Meaning | OpenECraft area |
| --- | --- | --- | --- |
| CabMechCabinet | 15000 | Enclosure | Enclosures |
| CabMechHousing | 15100 | Housing | Enclosures |
| CabMechConduit | 15101 | Duct or conduit | Rails and ducts |
| CabMechBodyAccessoryInside | 15102 | Accessory inside the enclosure | Mounting parts |
| CabMechInterlockingsystem | 15103 | Locking system | Mounting parts |
| CabMechSystemAccessory | 15104 | System accessory | Mounting parts |
| CabMech19Inch | 15105 | 19-inch part | Mounting parts |
| CabMechRoutingAccessory | 15106 | Routing accessory | Rails and ducts |
| CabMechBusBar | 15500 | Busbar (mechanical) | Busbars |
| CabVirtCopperbundle | 15530 | Copper bundle | Busbars |
| CabVirtBusbarsystem | 15550 | Busbar system | Busbars |
| AreaDefinition | 16000 | Area definition | Layout aids |
| CabVirtNC | 16001 | NC data object | Layout aids |
| CabVirtAuxiliaryElement | 16002 | Auxiliary element | Layout aids |
| Routing | 16100 | Routing | Layout aids |
| ViewPlacement | 16200 | View placement | Layout aids |

## 4. Representation types

A function can appear in several representation types; each placed symbol belongs to one. Window macros hold
content per representation type (`WindowMacro.Enums.RepresentationType`):

| Representation type | Value | Meaning |
| --- | --- | --- |
| Default | -1 | The representation type of the context |
| Neutral | 0 | Not bound to a representation type |
| MultiLine | 1 | Multi-line schematic |
| SingleLine | 2 | Single-line schematic |
| PairCrossReference | 3 | Pair cross-reference (contact image) |
| Overview | 4 | Overview |
| Graphics | 5 | Graphics without function |
| ArticlePlacement | 6 | 2D panel layout |
| PI_FlowChart | 7 | P&I diagram |
| Fluid_MultiLine | 8 | Fluid schematic |
| Cabling | 9 | Topology |
| ArticlePlacement3D | 10 | 3D layout space |
| Functional | 11 | Functional diagram |
| Planning | 12 | Pre-planning |
| FluidFunctionalOverview | 13 | Fluid function overview |

Functions record in which representation types they exist (properties 20286, 20333, 20445 and 20470 to 20474, and
20673 to 20675 for pair cross-references in multi-line, fluid and P&I diagrams).

## 5. Symbol types

The type of a symbol says how the symbol itself behaves on a page, apart from the function it represents
(`MasterData.Symbol.SymbolType`):

| Symbol type | Value | Meaning |
| --- | --- | --- |
| Undefined | 0 | No type |
| Function | 1 | Symbol of a function |
| Routing | 2 | Corner of a connection |
| InterruptionPoint | 3 | Interruption point |
| DynamicRouting | 4 | Routing with drawn graphics |
| LocationBox | 5 | Structure box (still called location box in the API) |
| ConnectionBreakpoint | 6 | Stops automatic connecting |
| BoxFunction | 7 | Black box |
| TextFunction | 8 | Function shown as text |
| CableDefinitionLine | 9 | Cable definition line |
| Shielding | 10 | Shield |
| PotentialDefinition | 11 | Potential definition point |
| ConnectionDefinition | 12 | Connection definition point |
| PotentialTerminal | 13 | Potential connection point |
| StrandDistributorTNode | 14 | Connection point of a bundle |
| TNodeUp, TNodeRight, TNodeDown, TNodeLeft | 16 to 19 | T-junctions in four directions |
| RoutingCross | 20 | Crossing of two connections |
| RoutingBridge | 21 | Bridge between connections |
| StrandConnectorTNode, StrandConnectorDoubleJunction, StrandConnectorAngle, StrandInterconnector, StrandConnectorStraightLine | 22 to 26 | Bundle connectors: T, X, L, inter-connector, straight |
| PLTPlacement | 27 | P&I placement |
| Vessel | 28 | Vessel |
| PLTFunction | 29 | P&I function |
| MacroBox | 30 | Macro box |
| PolygonFunction | 31 | Function drawn as a polygon |
| Placeholder | 32 | Placeholder object |
| NetDefinition | 33 | Net definition point |
| DynamicFunction | 34 | Function with drawn size |
| ContourDefinitionPoint | 35 | Contour definition point |
| DeletedObjectInfo | 36 | Marker of a deleted object |
| CablingRoutingFulcrum, CablingSegment, CablingInterruptionPoint | 37 to 39 | Topology: routing point, segment, interruption point |
| Graphic | 40 | Graphic |
| Pipejunction | 42 | Pipe junction |
| Cabling_function | 43 | Topology function |
| ProcessDefinition, ProcessTerminal | 44, 45 | Process definition point, process connection point |
| PacketDefinitionLine | 46 | Packet definition line |
| StructureSegment | 47 | Pre-planning structure segment |
| PlanningObject | 48 | Pre-planning object |
| Phasebar | 49 | Phase busbar |
| DrillPatternBox | 50 | Drilling pattern box |
| TubeDefinitionLine, HoseDefinitionLine | 51, 52 | Tube and hose definition lines |
| CablingDistribSegment | 53 | Topology distribution segment |
| PlaConnectionObject, PlaConnectionDirection | 54, 55 | Pre-planning connection object and direction |

Symbols are kept in symbol libraries; each symbol has variants (A to H: orientations and mirror images) and a
function definition.

## 6. Connection points

| Enumeration | Values |
| --- | --- |
| Connection point type (`Pin.ConnPointType`) | Neutral 0, Wiring 1, Jumper 2, Direct 3, Fibre optic 4, Radio 5, Non-electrical 6, Functional 7, Fluid 8, Internal 9, Process 10, Saddle jumper 11; Invalid -1 |
| Direction (`PinBase.Directions`, combinable) | Undefined 0, Up 1, Right 2, Down 4, Left 8 |
| Signal type (`Pin.SignalType`) | Neutral 0, Sensor 1, Actuator 2, Connection supply 3, Device supply 4, Source 5, Digital input 6, Digital output 7, Analog input 8, Analog output 9, Bus source 10, Bus in 11, Bus out 12, Pressure port 13, Suction port 14, Bus end 15; Invalid -1 |
| Fluid port type (`Pin.PortTypes`) | Neutral 0, Pressure line 1, Control line 2, Drain line 3, Process medium 4, Heating and cooling medium 5, Reservoir line 6, Working line 7; Invalid -1 |
| Termination (`ConnectionCategory`) | Undefined 0, Single screw clamp 1, Double screw clamp 2, Cage clamp 3, Insulation displacement 4, Screw 5, Ferrule 6, Plug 7, Solder 8, Plug-in 9, Nipple 10, Internal thread 11, External thread 12, Compression nut 13, Compression fitting 14, User defined 15 |
| Kind of connection (`Connection.Enums.KindOfWire`) | Individual connection 0, Cable 1, Conduit 2, Phase busbar 3, Line 4 |
| Potential type (`Base.Enums.PinPotentialType`) | Neutral 0, L 1, N 2, PE 3, Plus 4, M 5, Minus 6, SH (shield) 7, PEN 8; Invalid -1 |

**Bus systems** (`Base.Enums.BusSystemType`), the kinds of network a bus port belongs to:

| Values |
| --- |
| Other 0, CAN bus 1, DeviceNet 2, EtherCAT 3, Ethernet 4, Foundation Fieldbus 5, Interbus 6, LightBus 7, Local bus 8, Modbus 9, MPI bus 10, Profibus 11, Profinet 12, AS-i 13, Local bus extension 14, X2X 15, Powerlink 16, CC-Link 17, ControlNet 18, DALI 19, EIB 20, EtherNet/IP 21, FIPIO 22, LON 23, RS-232 / RS-485 24, SERCOS interface 25, USB 26, IP-Link 27, Axioline 28, DIO bus 29, RIO bus 30, ERIO bus 31, RIO/DIO bus 32, MDI I/O bus 33, VARAN 34, CC-Link IE 35, Modbus TCP 36, SERCOS III 37, DRIVE-CLiQ 38, SSCNET III 39, CC-Link IE Control 40, CC-Link IE Field 41, IO-Link 42, SSI 43, ET connection 44, CC-Link IE Field Basic 45, Port to port 46, MELSECNET/H 47, EtherCAT P 48, EtherCAT G 49, BACnet 50, KNX 51 |

## 7. Page types

The document types of pages and master data (`DocumentTypeManager.DocumentType`). Negative values are master data and
internal documents, not project pages.

| Group | Types (value) |
| --- | --- |
| Schematics | Multi-line 1, Single-line 2, Overview 3, Fluid schematic 34, P&I diagram 38, Graphics 7, Topology 43, Planning 54, Fluid function overview 63, Logocad Triga 6 |
| Panel layout | Panel layout 8, Panel layout caption 29, Model view 40, Drilling plan 58, Conduit line plan 57 |
| External | External document 5 |
| Device reports | Device list 13, Distributed device list 56, Parts list 22, Parts sum list 30, Manufacturer list 39, Mounting list 41, Assembly / module overview 55, Device connection diagram 25 |
| Terminal and plug reports | Terminal diagram 9, Terminal connection diagram 10, Terminal line-up diagram 12, Terminal strip overview 15, Plug diagram 28, Plug connection diagram 27, Plug overview 23 |
| Cable and connection reports | Cable layout 4, Cable connection diagram 26, Cable overview 21, Connection list 19, Interconnect diagram 11, Potential overview 20, Signal overview 59 |
| Topology reports | Routing path list 44, Routing path diagram 45, Routed cables 46 |
| PLC reports | PLC card overview 16, PLC diagram 24 |
| Project reports | Title page 17, Table of contents 14, Structure identifier overview 31, Revision overview 35, Project options overview 36, Placeholder object overview 37, Symbol overview 18, Form overview 32, Plot frame overview 33 |
| Process and pre-planning reports | Process overview 47, PCT loop legend 42, Structure segment overview 48 and plan 49, Planning object overview 50 and plan 51, Segment template overview 52 and plan 53, Pipe class overview 60, Substance overview 62 |
| Master data and internal | Plot frame -1, Pair cross-reference -2 (multi-line -14, fluid -15, P&I -16), External -3, Form -4, Copper form -13, Symbol -5, Panel layout detail -6, Outline extrusion -7, Panel layout 3D -8, Outline NC data -10, Macro -11, Functional -12 |
| None | Undefined 0 |

## 8. Objects of a project

The kinds of object in an EPLAN project, from the classes of the 2027 data model (`Eplan.EplApi.DataModel` and
`EObjects`). Every one is a stored object with an internal object identifier.

| Group | Objects |
| --- | --- |
| Project and pages | Project, page, project settings and schemes, project sections, location (structure identifier), user information |
| Functions | Function (a placed or unplaced function of a device), boxed device (black box), device group, device list entry, merged function (all representations of one function), PLC input / output, safety point |
| Terminals and plugs | Terminal strip, terminal, terminal accessory, bridge (jumper), plug strip, plug, bus terminal |
| Cables and harnesses | Cable, cable unit, shield, harness, strand connector, strand inter-connector, daisy chain |
| Connections | Connection, merged connection, dynamic connection line, connection definition point, potential definition, net definition point, piping definition, interruption point |
| Parts | Part (article) with accessory, assembly and module, part reference, merged part reference |
| Placement and graphics | Placement, symbol reference, view part (model view), structure box (`LocationBox`; section 11), block, group, protected group, dimension group, context property placement |
| Macros and variants | Macro box, macro entry, placeholder object, option, option group, option fragment |
| Reports | Report block, report block reference |
| Definitions | Function definition, property definition, user-defined property definition |
| Change tracking | Deleted object information |

The other namespaces of the data model add these objects:

| Area | Objects |
| --- | --- |
| Graphics (`DataModel.Graphics`) | Line, polyline, rectangle, arc, spline, text, path function text, property placement, image, hyperlink, QR code, comment (with a review state), contact image, dimension item and dimension circle, graphical layer and layer table, placeholder with variables and value sets, view placement, topology line, shield, locked mounting area |
| Layout space (`DataModel.E3D`) | Cabinet, mounting panel, mounting rail, duct, busbar, busbar system, copper bundle, component, function 3D, placement 3D, 3D placeholder, group 3D, installation space, area and placement area, plane, drilling, mesh, auxiliary line, 3D property placement, 3D connection, routing segment, routing spline, routing hose, routing accessory; mates that snap parts to points, lines, grids, planes, handles, mounting points and mounting lines |
| Pre-planning (`DataModel.Planning`) | Planning object, planning segment (with macro placeholders and PLC addresses), structure segment, segment definition, segment placement, segment template, PCT loop and PCT loop function, vessel, property configuration |
| Topology (`DataModel.Topology`) | Routing segment, routed connection |
| Revisions (`DataModel.Revisions`) | Comparison of two project states, with entries and entry details per changed object |

## 9. Master data

Master data is kept outside the project and copied into it when used:

| Kind | Notes |
| --- | --- |
| Symbol library | Symbols with their variants (A to H), symbol type (section 5) and function definition |
| Function definition library | The tree of section 1 |
| Plot frames | Drawn frames with path areas |
| Layers | Graphical layers of a project with their text and box settings; transient layers for temporary display |
| Forms | Report forms, one document type each (section 7) |
| Macros | Window, symbol, page and pre-planning macros, with value sets, variants, representation types (section 4) and a numbering mode for inserting |
| Parts | Parts database with function templates, accessories and product groups |
| Dictionary | Translations of project texts |
| Schemes and settings | Numbering, check, report, filter and other schemes |

## 10. Mounting planes

Panel layout planes and enclosure parts have item types of their own (`Base.Enums.ItemType`), which the panel layout
import needs:

| Group | Types (value) |
| --- | --- |
| Enclosure parts | Unknown 0, vertical profiles 2 to 5, horizontal profile 6, walls left 7, right 8, back 11, common 12; floor 9, roof 10; doors common 14, left 15, right 16; profiles common 133, horizontal roof 137, horizontal floor 138 |
| Drilling patterns | Rectangle 1000, rounded rectangle 1001, chamfered rectangle 1002 |
| Planes | Plane 10001; front 10002, back 10003; door outside and inside 10004 and 10005, left door 10006 and 10007, right door 10008 and 10009; walls outside and inside: left 10010 and 10011, right 10012 and 10013, roof 10014 and 10015, floor 10016 and 10017, back 10018 and 10019, any 10020 and 10021 |
| Profile planes | Profile 10022; left, right, back, front, bottom, top 10023 to 10028; outside left, right, back, front 10029 to 10032; vertical left, right, back, front 10035 to 10038; door, left door, right door 10041 to 10043; 19-inch front 10046 |
| Other planes | Bottom plate top and bottom 10033 and 10034, bottom plate 10040, NC front 10039, flange plate top and bottom 10044 and 10045, copper 10047 |

## 11. Structure identifiers and structure boxes

**Structure identifiers.** Every page and function can carry a structure identifier, the aspects of IEC 81346 and
IEC 61355 written before the device tag. EPLAN knows these aspects, each with a prefix:

| Aspect | Prefix | Meaning |
| --- | --- | --- |
| Functional assignment | `==` | The plant or system part the function serves |
| Higher-level function | `=` | The function of the plant |
| Installation site | `++` | The building, room or site |
| Mounting location | `+` | The enclosure or location of the device |
| Document type | `&` | The kind of document (IEC 61355) |
| User-defined | `#` | An aspect the project defines |
| Device tag | `-` | The device itself (product aspect) |

- Each aspect has a main identifier and sub-identifiers 1 to 9, each with a description of its own (properties in
  the 1000s, for example 1301 onwards for the sub-identifiers of the functional assignment, 1601 onwards for the
  user-defined ones and 1631 onwards for their descriptions; the full list is open, section 12).
- The project's structure settings decide which aspects pages and functions use and how identifiers are written.
  The structure boxes have a format of their own (property `PROJ_HIERARCHY_LOCATIONBOX`).
- A device tag is written relative to the page: aspects that equal the page's are not shown.
- Subordinate device tags (a device inside another, such as a card in a rack) have their own prefix, counter and
  sub-counter (properties 20016 to 20019).

**Structure boxes** (`LocationBox` in the API, symbol type 5) are frames drawn on a page around a group of functions.

- A structure box carries structure identifiers, and the functions inside it take them instead of the page's. That
  is how one page can show devices of several mounting locations or plant parts.
- It is not a device and has no part; it only assigns structure.
- Of several boxes with the same identifiers, one can be the main placement (property `LOCATIONBOX_MAINPLACEMENT`),
  to which cross-references between the boxes point; without one, the first box on the pages is used.
- OpenECraft has structure boxes already (`crates/openecraft-core/src/structure_boxes.rs`).

## 12. Still to document

Every namespace of the 2027 data model is covered above: `DataModel`, `EObjects`, `Graphics`, `E3D`, `MasterData`,
`Planning`, `Topology`, `Revisions` and `Helpers` (settings only), and `Base.Enums`. What is still missing:

| Topic | What is missing | Where it can come from |
| --- | --- | --- |
| Function definition tree | The groups and definitions below each category, their numbers and their connection points | Sample exports from an EPLAN installation (roadmap item 0.11); not in the public help |
| Property numbers | The mapping of EPLAN property numbers to OpenECraft properties, for import, including the full list of structure identifier properties | The public property overview of the help, written as our own table; started only where an importer needs it |
| Project XML export | The structure of EPLAN's project XML (pages, functions, connections, parts) | Sample exports (item 0.11) |
| Values of further enumerations | Listed by name only: arc types, dimension types, units and line ends, text alignment, docking and language modes, contact image types, comment review states, view types, styles and scales, fill patterns, mate types, 3D routing types, busbar bending, plane modes, numbering modes of macros, PLC address directions, comparison states, project hierarchy and location sort order | The 2027 API reference, as needed by an importer |
| Settings and schemes | The settings a project and a scheme hold (numbering, cross references, checks, reports, filters) | The help pages of each setting dialog |
| Check messages | The numbered messages of the project check and their categories | The help's message list; only if an importer or a migration guide needs it |
| Forms and plot frames | The placeholder texts and data areas of forms and frames | The help pages of the form editor |
| Verification | Part of the main `DataModel` class list (after `Transaction`) and its enumeration list were read from a summary of the page, not line by line | A second reading of the namespace page |

Already covered in code rather than here: EDZ archives and the EPLAN parts XML (`openecraft-edz`, `openecraft-parts`),
EPLAN window macros (`.ema`, `crates/openecraft-core/src/symlib/ema.rs`) and EPLAN product groups
(`openecraft-parts`).
