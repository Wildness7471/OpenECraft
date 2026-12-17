# API enumerations

Every enumeration of the 2027 API with its members and numeric values, by namespace. Enumeration members and values are
interface facts; the short notes in brackets are our own wording. The enumerations that [structure.md](structure.md)
already explains in depth are only linked here. OpenECraft keeps its own enums in Rust and does not copy EPLAN's numeric
values into its file format (see [IDs](../architecture/ids-and-names.md#ids)); the values matter for import and export of EPLAN
data and for the automation interface ([24-automation.md](24-automation.md)).

| | |
| --- | --- |
| **Sources** | 2027 API reference, one page per enumeration (read 2026-11-28 and 2026-11-29); no page failed |
| **Inventory** | [inventory/api-2027.tsv](inventory/api-2027.tsv), rows of kind Enumeration (268) |

How to read the tables:

- **Bits**: `yes ([Flags])` when the page shows the Flags attribute, so values combine by bitwise or. `no` means the page
  shows no Flags attribute. Where a page says nothing but the values are single bits, the cell says so.
- Enumerations are grouped by the namespace of the API item; the name is the nested path inside its class (for example
  `Pin.SourceOrTarget` is `SourceOrTarget` inside class `Pin`). Names are spelled as the API spells them, typos included.
- Counts: 268 rows of kind Enumeration = 184 tables below + 15 linked to structure.md or too large to list (next section)
  + 69 property ID lists (last section).

## Enumerations explained in structure.md

| Enumeration | Where |
| --- | --- |
| `Base.Enums.FunctionCategory` ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.Enums.FunctionCategory.html)) | [structure.md section 3](structure.md#3-function-categories) |
| `DataModel.MasterData.WindowMacro.Enums.RepresentationType` ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.MasterData.WindowMacro+Enums+RepresentationType.html)) | [structure.md section 4](structure.md#4-representation-types) |
| `DataModel.MasterData.Symbol.SymbolType`, `MasterData.MDSymbol.Enums.SymbolType` ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.MasterData.Symbol+SymbolType.html), [MD](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDSymbol+Enums+SymbolType.html)) | [structure.md section 5](structure.md#5-symbol-types) |
| `Pin.ConnPointType`, `PinBase.Directions`, `Pin.SignalType`, `Pin.PortTypes`, `ConnectionCategory`, `Connection.Enums.KindOfWire`, `Base.Enums.PinPotentialType`, `Base.Enums.BusSystemType` ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Pin+ConnPointType.html) and siblings) | [structure.md section 6](structure.md#6-connection-points) |
| `DocumentTypeManager.DocumentType` ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.DocumentTypeManager+DocumentType.html)) | [structure.md section 7](structure.md#7-page-types) |
| `Base.Enums.ItemType` ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.Enums.ItemType.html)) | [structure.md section 10](structure.md#10-mounting-planes) |
| `ApplicationFramework.LicenseOptions` ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.AFu~Eplan.EplApi.ApplicationFramework.LicenseOptions.html)) | Not a value list worth copying: a very large list of license feature IDs (the page is 240 000 characters). Members are named after products and APIs (examples read: `APIExtension` 725, `APIExtensionPartsmanagement` 1880, `APIRuntimeApplication0001` 2500 to `APIRuntimeApplication1213` 3712, value = number in the name + 2499, `_3DEXPERIENCEConnector` 4786); the rest of the page was not read. Not listed: a license catalogue is no editing capability |

## Enumerations by namespace

### Eplan.EplApi.ApplicationFramework

| Enumeration | Bits | Values |
| --- | --- | --- |
| [LicenseType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.AFu~Eplan.EplApi.ApplicationFramework.LicenseType.html) | no (not marked) | NoLicense 0, Local 1, Remote 2, Borrowed 5 |
| [QuietModes](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.AFu~Eplan.EplApi.ApplicationFramework.QuietModes.html) | no | ShowAllDialogs 0, ShowNoDialogs 1, ShowSomeDialogs 2, Undefined -1 (dialog suppression level of the application) |

### Eplan.EplApi.Base

| Enumeration | Bits | Values |
| --- | --- | --- |
| [EnumDecisionIcon](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.EnumDecisionIcon.html) | no | FatalError 0, Question 1, Exclamation 2, Information 3 (icon of a decision dialog) |
| [EnumDecisionReturn](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.EnumDecisionReturn.html) | no | ERROR_WHILEOPENINGDECIDER -2, SYSERROR_NOTQUIET -1, Undefined 0, Ok 1, Cancel 2, Abort 3, Retry 4, Ignore 5, Yes 6, No 7, Close 8, YesAll 1000, NoAll 1001 (answer of a decision dialog) |
| [EnumDecisionType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.EnumDecisionType.html) | no | YesNo 0, OkCancel 1, YesAllNoAllCancel 2, YesAllNoAll 3, RetryCancel 4, YesNoCancel 5, Ok 6 (button set of a decision dialog) |
| [ISettings.CreationFlag](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.ISettings+CreationFlag.html) | no | Insert 0, Overwrite 1 (what to do when a setting exists) |
| [ISettings.SettingType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.ISettings+SettingType.html) | no | Invalid 0, Bool 1, Int 2, UInt 3, Long 4, ULong 5, Double 6, String 7, MLString 8 (multilingual string), Numeric 9 |
| [ISOCode.Language](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.ISOCode+Language.html) | no | 120 members `L_<lang>_<COUNTRY>` (value): L___ 0; ar: BH 1, DZ 2, AE 5, EG 6, IQ 7, JO 8, KW 9, LB 10, LY 12, MA 13, OM 14, QA 15, SA 16, SY 18, TN 20, YE 26; af_ZA 3, am_AM 4, bg_BG 11, ca_ES 17, cs_CZ 19, da_DK 21, de_DE 22, dz_BT 23, el_GR 24, en_US 25, es_ES 27, et_EE 28, en_AU 29, en_CA 30, fi_FI 31, en_IE 32, fo_FO 33, fr_FR 34, en_NZ 35, en_ZA 36, es_AR 37, es_BO 38, es_CL 39, es_CO 40, es_CR 41, es_DO 42, he_IL 43, hi_IN 44, hr_HR 45, hu_HU 46, es_EC 47, es_GT 48, id_ID 49, es_HN 50, es_MX 51, is_IS 52, it_IT 53, es_NI 54, ja_JP 55, es_PA 56, ka_GE 57, kk_KZ 58, kl_GL 59, km_KH 60, es_PE 61, ko_KR 62, es_PR 63, es_PY 64, es_SV 65, ky_CY 66, es_UY 67, es_VE 68, fr_BE 69, fr_CA 70, lt_LT 71, lv_LV 72, ms_BN 73, nl_BE 74, mk_MK 75, pt_BR 76, sq_AL 77, sr_CY 78, sr_LT 79, ms_MY 80, mt_MT 81, my_BU 82, ss_SZ 83, su_SD 84, nl_NL 85, no_NO 86, sv_FI 87, sv_SE 88, sy_SY 89, th_TH 90, pl_PL 91, tr_TR 92, pt_PT 93, uk_UA 94, ur_IN 95, ur_PK 96, ro_RO 97, ru_RU 98, vi_VN 99, zh_CN 100, zh_HK 101, zh_MO 102, zh_SG 103, zh_TW 104, sk_SK 105, sl_SI 106, uz_CY 107, uz_LT 108, so_SO 109, en_EN 110, bs_BA 111, hr_BA 112, sr_BA 113, fa_IR 114, eu_ES 115, az_AZ 116, yy_XX 117, mn_MN 118, ne_NP 119 |
| [MessageLevel](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.MessageLevel.html) | no | Trace 0, Message 1, Warning 2, Assert 3, Error 4, FatalError 5 |
| [Unit](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.Unit.html) | no | 354 members, named `<UnitGroup>_<unit>` (examples: Length_cm 262, Current_A 1286, Area_mm2 3584, Frequency_Hz 1024, Filesize_b 5120, Capacitance_Farad 7424, Inductance_Henry 9472); EMPTY 0. Value = group number x 256 + index inside the group (checked on the 80 members read: Current 5 -> 1280 to 1294, Area 14 -> 3584 to 3606). Regional variants carry a suffix (`_ch`, `_ru`). Members beyond the first 80 (alphabetical) not read |
| [UnitGroup](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Baseu~Eplan.EplApi.Base.UnitGroup.html) | no | Nothing 0, Length 1, Weight 2, Time 3, Frequency 4, Current 5, Voltage 6, Resistance 7, Power 8, Temperature 9, Pressure 10, Work 11, Amount_of_Substance 12, Luminosity 13, Area 14, Volume 15, Radius 16, Weight_per_Length 17, VolumeStream 18, WeightStream 19, Filesize 20, TransmissionRate 21, Quantity 22, Conductivity 23, TemperatureCoefficient 24, RotationalSpeed 25, Mass_per_Volume 26, Speed 27, DynamicViscosity 28, Capacitance 29, SoundPressureLevel 30, Emission 31, MomentOfInertia 32, ThermalConductance 33, Percentage 34, NormVolumeStream 35, RelativeHumidity 36, Inductance 37, InductancePerLength 38 |

### Eplan.EplApi.BaseRemoting

| Enumeration | Bits | Values |
| --- | --- | --- |
| [_kResponse](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.AFu~Eplan.EplApi.BaseRemoting._kResponse.html) | no | reqUndefined 0, reqRejected 1, reqExecuted 2, reqNotExecuted 3, reqTransmitted 4, serverBusy 5, clientNotConnectedToServer 6, timeOutIntervalElapsed 7, reqExceptionRaisedInServer 8, reqExceptionRaisedInClient 9 (answer of a remote call) |
| [_SynchronizationMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.AFu~Eplan.EplApi.BaseRemoting._SynchronizationMode.html) | no | Undefined 0, Wait 1, NoWait 2 (remote call waits for the result or not) |

### Eplan.EplApi.DataModel

| Enumeration | Bits | Values |
| --- | --- | --- |
| [ConnectionPointSide](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.ConnectionPointSide.html) | no | Undefined 0, External 1, Internal 2 |
| [ContextPropertyPlacement.Enums.BasePoint](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.ContextPropertyPlacement+Enums+BasePoint.html) | no | InsertionPoint 0, UpperLeft 1, UpperRight 2, LowerLeft 3, LowerRight 4, UpperCenter 5, LowerCenter 6, MiddleLeft 7, MiddleRight 8, MiddleCenter 9, CableCenter 13, CableUpperLeft 14, CableLowerRight 15, Terminal 16, AutoY 17 (anchor of a placed property text) |
| [DimensionGroup.Enums.DimensionType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.DimensionGroup+Enums+DimensionType.html) | no | BaseLine 1, Incremental 2, Continued 3 |
| [DMObjectsFinder.Enums.Navigators](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.DMObjectsFinder+Enums+Navigators.html) | no | PanelLayout2D 0, BillOfMaterials 1, Devices 2, LayoutSpace 3, Pages 4, SegmentTemplates 5, PrePlanning 6, Topology 7, TerminalStrips 8, Plugs 9, PLC 10, Cables 11, Connections 12, MountingLayout3D 13, InterruptionPoints 14, SymbolSelection 15, Potentials 16 (the navigators of the editor) |
| [Function.Enums.SearchDirection](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Function+Enums+SearchDirection.html) | no | Standard 0, Alternative 1 |
| [IWriteProtection.WriteProtectionKind](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.IWriteProtection+WriteProtectionKind.html) | no mark; values are powers of two | Unset 0, Disabled 1, Manual 2, Sub_project_mgmt 4, Design_space 16, Planning 32 (why an object is write protected) |
| [MacroBox.Enums.InsertMacroBox](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.MacroBox+Enums+InsertMacroBox.html) | no | FromProjectSettings 0, Yes 1, No 2 |
| [MacroBox.Enums.TakeConnectionPointDesignationsIntoAccount](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.MacroBox+Enums+TakeConnectionPointDesignationsIntoAccount.html) | no | FromUserSettings 0, Yes 1, No 2 |
| [MacroBox.Enums.TypeOfUsage](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.MacroBox+Enums+TypeOfUsage.html) | no | Undefined 0, Definition 1, Reference 2, Inferior 3 (role of a macro box) |
| [NetDefinitionPoint.NetbasedRoutingSymbols](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.NetDefinitionPoint+NetbasedRoutingSymbols.html) | no | NO 0, YES 1, READ_FROM_SETTINGS 2 |
| [Pin.SourceOrTarget](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Pin+SourceOrTarget.html) | no | Undefined 0, Source 1, Target 2 |
| [PlaceHolderText.Enums.GroupType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.PlaceHolderText+Enums+GroupType.html) | no | Undefined -1, Header 0, Data 1, Caption 2, Footer 3, PageFooter 4, NoGroup 5 (part of a report form) |
| [PlaceHolderText.Enums.Type](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.PlaceHolderText+Enums+Type.html) | no | Text 0, Symbol 1, GraphicJumperAll 2, GraphicJumperSaddle 3, GraphicJumperWire 4, GraphicJumperWireInternal 5, GraphicJumperWireExternal 6, Cabletable 7, Wiretable 8, Hyperlink 9, SumSubtotal 10, SumSubtotalPlusAccumulation 11, SumAccumulation 12, SumTotal 13, GraphicJumperJackside 14, GraphicJumperPinside 15, GraphicJumperSaddleInternal 16, GraphicJumperSaddleExternal 17, GraphicJumperWireInsertion 18, GraphicJumperWireInsertionInternal 19, GraphicJumperWireInsertionExternal 20, GraphicJumperSwitchableInternal 21, GraphicJumperSwitchableExternal 22 (what a form placeholder shows) |
| [Placement.Visibility](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Placement+Visibility.html) | no | Visible 0, Invisible 1, ByLayer 2 |
| [Project.FunctionGroup](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Project+FunctionGroup.html) | no | Page 0, Common 1, Terminal 2, Plug 3, BlackBox 4, Cable 5, InterruptionPoint 6, Bus 7, Fluid 8, FluidDistributor 9, MechanicalDevice 10, LocationBox 11, PLC 12 (kind of function counted or filtered at project level) |
| [Project.Hierarchy](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Project+Hierarchy.html) | no | NotSpecified -1, Functional 0, Plant 1, Place 2, Location 3, Installation 4, Document 5, UserDef 6, Product 7 (structure identifier hierarchies; see [structure](structure.md#11-structure-identifiers-and-structure-boxes)) |
| [Project.LocationRelativePosition](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Project+LocationRelativePosition.html) | no | Before 0, After 1 |
| [Project.LocationSortOrder](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Project+LocationSortOrder.html) | no | Back 0, Alphabetic 1 (where a new location goes) |
| [Project.ProjectType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Project+ProjectType.html) | no | Schematic 1, Macro 2 |
| [ProjectManager.CopyMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.ProjectManager+CopyMode.html) | no mark | All 0, WithoutEvaluation 1, OnlyProjecthead 2, OnlyLogic 3, Snapshot 32768 |
| [ProjectManager.DatabaseVersion.Status](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.ProjectManager+DatabaseVersion+Status.html) | no | NeedsUpgrade 0, IsCompatible 1, IsIncompatible 2 |
| [ProjectManager.OpenMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.ProjectManager+OpenMode.html) | no | Standard 0, ReadOnly 1, Exclusive 3 |
| [ProjectSections.Enums.State](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.ProjectSections+Enums+State.html) | no | Enabled 0, Disabled 1, EnabledTemporary 2 |
| [PropertyDefinition.PropertyType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.PropertyDefinition+PropertyType.html) | no | Bool 1, Long 4, Double 6, String 7, Point 13, Time 14, MultilangString 15, Coord 16, ValueWithUnit 26 |
| [RoutingDirections](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.RoutingDirections.html) | no | Automatic 0, MoveUp 1, MoveDown 2, ToTheLeft 3, ToTheRight 4 |
| [SymbolReference.PointVariant](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.SymbolReference+PointVariant.html) | no | NOT_RELEVANT 0 (spelled NOT_RELVANT), NOT_SPECIFIC 1, POINT_WIRING 2, TARGET_WIRING 3 |
| [SymbolReference.PropertyPlacementType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.SymbolReference+PropertyPlacementType.html) | no | Component 0, ConnectionPoint 1 |
| [UserDefinedPropertyDefinition.Enums.CategoryType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.UserDefinedPropertyDefinition+Enums+CategoryType.html) | no | Data 1, Formats 2, Settings 3, Special 4, Editing 5, Macro 6, Supplement 7, General 8, Category 9, Revision 10, Status 11, Device 12, PLCData 13, Part 14, Customer 15, EndCustomer 16, ArchiveData 17, CableData 18, Messages 19, Connection 20, PPE 21, FunctionData 22, SymbolData 23, PrePlanning1 to PrePlanning8 24 to 31, PowerDissipation 32, BusData 40 (tab of the property dialog a user property is shown on) |
| [UserDefinedPropertyDefinition.Enums.ClientType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.UserDefinedPropertyDefinition+Enums+ClientType.html) | no | Page 4, Project 14, Function 17, Connection 18, ArticleReference 68, InterruptionPoint 70, PlanningSegment 218 (object kind the property belongs to) |
| [UserDefinedPropertyDefinition.Enums.InputAidType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.UserDefinedPropertyDefinition+Enums+InputAidType.html) | no | SelectionList 5000, SelfExtendingSelectionList 5101, FreeInput 9000 |
| [UserDefinedPropertyDefinition.Enums.UnitGroup](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.UserDefinedPropertyDefinition+Enums+UnitGroup.html) | no | same 39 values as Base `UnitGroup` (Nothing 0 to InductancePerLength 38) |

### Eplan.EplApi.DataModel.E3D

| Enumeration | Bits | Values |
| --- | --- | --- |
| [BasePointMate.Enums.Name](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.E3D.BasePointMate+Enums+Name.html) | no | 125 members: Undefined 0; FrameProfile / HousingExterior / HousingInterior, each as <Down\\|Up><Left\\|Right><Front\\|Rear> (8 corners each): FrameProfile 1 to 8, HousingExterior 9 to 16, HousingInterior 17 to 24 (order DownLeftFront, DownLeftRear, DownRightFront, DownRightRear, UpLeftFront, UpLeftRear, UpRightFront, UpRightRear); UserSupplementaryPoint1 to UserSupplementaryPoint100 = 25 to 124 (named base points of a 3D part) |
| [BusBar.Enums.BendingType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.E3D.BusBar+Enums+BendingType.html) | no | Unknown 0, Flat 2, Edgewise 3 |
| [Connection3D.Enums.RoutingType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.E3D.Connection3D+Enums+RoutingType.html) | no | Undefined 0, RoutingWithNetwork 1, RoutingWithoutNetwork 2 |
| [Mate.Enums.LogicalType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.E3D.Mate+Enums+LogicalType.html) | no | Undefined 0, UserMountingPoint 1000, UserGripPoint 1001, UserGripPointExt 1002, UserPointOfSourcePlane 1003, UserRefPoint 1004, UserMountingLine 1007 |
| [Mate.Enums.PlacementOptions](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.E3D.Mate+Enums+PlacementOptions.html) | yes ([Flags]) | None 0, ConsiderMountingClearance 32, AddToCabinet 256 |
| [Mate.Enums.RotationType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.E3D.Mate+Enums+RotationType.html) | no | Undefined 0, Fix 1, Free 2, R45 3, R90 4, R180 5 |
| [Mate.Enums.Type](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.E3D.Mate+Enums+Type.html) | no | Face 0, Point 1, Line 2, Fix 3, FreeRotation 4, Grid 5, GridLine 6 |
| [Placement3D.Enums.PlaneModeType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.E3D.Placement3D+Enums+PlaneModeType.html) | no | Unknown 0, Mounting 1, Master 2, Opposite 3, Profile 4 |

### Eplan.EplApi.DataModel.EObjects

| Enumeration | Bits | Values |
| --- | --- | --- |
| [Terminal.Bridge.Kinds](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.EObjects.Terminal+Bridge+Kinds.html) | no | Undetermined -1, Extern 0, Intern 1, Small 2, All 3, Saddleslot_3 6, Saddleslot_4 7, Saddleslot_5 8 (kind of terminal jumper) |
| [Terminal.ConnectionSide](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.EObjects.Terminal+ConnectionSide.html) | no | External 0, Internal 1 |

### Eplan.EplApi.DataModel.Graphics

| Enumeration | Bits | Values |
| --- | --- | --- |
| [Arc.Enums.Type](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.Arc+Enums+Type.html) | no | Arc 1, Circle 2, Ellipse 3 |
| [Comment.Enums.ReviewStateType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.Comment+Enums+ReviewStateType.html) | no | ReviewNone 0, Accepted 1, Rejected 2, Cancelled 3, Completed 4, InProgress 5 (state of a review comment) |
| [ContactImage.Enums.ContactImageType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.ContactImage+Enums+ContactImageType.html) | no | None 0, InPath 1, OnComponent 2 |
| [ContactImage.Enums.DisplayMaskType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.ContactImage+Enums+DisplayMaskType.html) | yes ([Flags]) | Undefined 0, UserSettings 1, ShowVertical 2, ShowFirstArticleUpper 4, ShowSecondTypeUpper 8, ShowOnComponent 16, RotateQVW 32, ShowAllQVW 64, ShowOwnQVW 128, ShowSymbols 256, SwapQVWVariant 512, ShowACLines 1024, ShowAsTable 2048, UseVariableTable 4096, MarkQVW 8192, ShowNoLeftProperty 16384, ShowNoRightProperty 32768, ShrinkText 65536, Rotate90 131072, Rotate180 262144, ShowFirstArticle_Lower 524288, ShowFirstTypeUpper 1048576, ShowFirstTypeLower 2097152, ShowSecondArticleUpper 4194304, ShowSecondArticleLower 8388608, ShowSecondTypeLower 16777216, ShowEmbeddedFrom 33554432 (display options of a contact mirror; QVW = EPLAN's name for the contact image) |
| [DimensionCircle.Enums.DimensionPrecision](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.DimensionCircle+Enums+DimensionPrecision.html) | no | None 0, OneTenth 1, OneHundredth 2, OneThousandth 3, OneTenThousandth 4, OneHundredThousandth 5, OneMillionth 6 (decimals shown) |
| [DimensionCircle.Enums.DimensionUnit](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.DimensionCircle+Enums+DimensionUnit.html) | no | Mm 1, Cm 2, M 4, Km 6, Inch 8, Inch2 9, Inch3 10 (three inch display styles) |
| [DimensionItem.Enums.DimensionLineTermination](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.DimensionItem+Enums+DimensionLineTermination.html) | no | Arrow 0, Without 1, Point 2, SmallPoint 3, Circle 4, ObliqueLine 12 |
| [DimensionItem.Enums.DimensionPrecision](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.DimensionItem+Enums+DimensionPrecision.html) | no | None 0, OneTenth 1, OneHundredth 2, OneThousandth 3, OneTenThousandth 4, OneHundredThousandth 5, OneMillionth 6 |
| [DimensionItem.Enums.DimensionType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.DimensionItem+Enums+DimensionType.html) | no | Linear 1, Aligned 2, Angular 3 |
| [DimensionItem.Enums.DimensionUnit](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.DimensionItem+Enums+DimensionUnit.html) | no | Mm 1, Cm 2, M 4, Km 6, Inch 8, Inch2 9, Inch3 10, Grad 33, Rad 34 |
| [GraphicalLayer.AlignmentType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.GraphicalLayer+AlignmentType.html) | no | TopLeft 1, TopCenter 2, TopRight 3, MiddleLeft 4, MiddleCenter 5, MiddleRight 6, BottomLeft 7, BottomCenter 8, BottomRight 9, BaseLineLeft 10, BaseLineCenter 11, BaseLineRight 12, SpecialLeft 13, SpecialCenter 14, SpecialRight 15, JicSpecialLeft 16, JicSpecialCenter 17, JicSpecialRight 18 |
| [GraphicalLayer.TextBoxType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.GraphicalLayer+TextBoxType.html) | no | Rectangle 1, Ellipse 2, No 3, Oval 4 |
| [GraphicalPlacement.FillPatternType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.GraphicalPlacement+FillPatternType.html) | no | NotFilled 0, Solid 1, System 2, Eplan 3, Bitmap 4, CommonCloud 5 |
| [PropertyPlacement.RelationType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.PropertyPlacement+RelationType.html) | no | Function 0, MainFunction 20064, ArticleReference 20190, Article 20191, MainFunctionArticleReference 20192, MainFunctionArticle 20193, ConnectionArticleReference 20194, ConnectionArticle 20195, SegmentArticleReference 20196, SegmentArticle 20197 (object a property text refers to; the large values are property IDs) |
| [PropertyPlacement.TextDockingStyle](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.PropertyPlacement+TextDockingStyle.html) | no mark; 512 + 256 = 768 | NoCentering 0, AllPropertyTexts 128, FirstPropertyText 256, FirstTwoPropertyTexts 512, FirstThreePropertyTexts 768 |
| [TextBase.AlignmentBoxType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.TextBase+AlignmentBoxType.html) | no | None 0, Rectangle 1, Ellipse 2 (box drawn round a text) |
| [TextBase.JustificationType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.TextBase+JustificationType.html) | no | FromLayer 0, then the 18 anchors of `GraphicalLayer.AlignmentType`: TopLeft 1, TopCenter 2, TopRight 3, MiddleLeft 4, MiddleCenter 5, MiddleRight 6, BottomLeft 7, BottomCenter 8, BottomRight 9, BaseLineLeft 10, BaseLineCenter 11, BaseLineRight 12, SpecialLeft 13, SpecialCenter 14, SpecialRight 15, JicSpecialLeft 16, JicSpecialCenter 17, JicSpecialRight 18 |
| [TextBase.TextBoxType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.TextBase+TextBoxType.html) | no | FromLayer 0, Rectangle 1, Ellipse 2, None 3, Oval 4 |
| [TextBase.TextDockingDirection](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.TextBase+TextDockingDirection.html) | no mark; single bits | DockToBottom 8, DockToTop 16, DockToRight 32, DockToLeft 64 |
| [TextBase.TextLanguageMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.TextBase+TextLanguageMode.html) | no | LangModeAll 0, LangModeAllSideBySide 1, LangModeVariable 2, LangModeFix 3 (how a multilingual text is shown) |
| [ViewDirectionType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.ViewDirectionType.html) | no | Default 0, FromBelow 1, FromTop 2, FromLeft 3, FromRight 4, FromFront 5, FromBack 6, IsoSouthEast 7, IsoSouthWest 8, IsoNorthEast 9, IsoNorthWest 10 (3D view directions) |
| [ViewPlacementType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.ViewPlacementType.html) | no | Undefined 0, Cabinet 1, Unfolding 3, DrillView 4 |
| [ViewScaleType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.ViewScaleType.html) | no | ScaleAutomatic 0, ScaleFit 1, ScaleManual 2 |
| [ViewStyleType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Graphics.ViewStyleType.html) | no | WireFrame 0, HiddenLine 1, Shading 2, SimplifiedHiddenLine 3, SimplifiedShading 4 |

### Eplan.EplApi.DataModel.MasterData

| Enumeration | Bits | Values |
| --- | --- | --- |
| [PageMacro.Enums.NumerationMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.MasterData.PageMacro+Enums+NumerationMode.html) | no | Ignore 0, None 1, Number 2, NumberWithQuestionMark 3, NumberPreferPrefix 4 (numbering of device tags when a macro is inserted) |
| [TransientLayer.AlignmentType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.MasterData.TransientLayer+AlignmentType.html) | no | TopLeft 1, TopCenter 2, TopRight 3, MiddleLeft 4, MiddleCenter 5, MiddleRight 6, BottomLeft 7, BottomCenter 8, BottomRight 9, BaseLineLeft 10, BaseLineCenter 11, BaseLineRight 12, SpecialLeft 13, SpecialCenter 14, SpecialRight 15, JicSpecialLeft 16, JicSpecialCenter 17, JicSpecialRight 18 (text anchor) |
| [WindowMacro.Enums.NumerationMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.MasterData.WindowMacro+Enums+NumerationMode.html) | no | None 1, Number 2, NumberWithQuestionMark 3, NumberPreferPrefix 4 (as the page macro mode without Ignore) |

### Eplan.EplApi.DataModel.Planning

| Enumeration | Bits | Values |
| --- | --- | --- |
| [PlanningSegment.PLCAddress.Enums.PlcAddressDirection](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Planning.PlanningSegment+PLCAddress+Enums+PlcAddressDirection.html) | no (values 0 to 2) | Undefined 0, Input 1, Output 2 |

### Eplan.EplApi.DataModel.Revisions

| Enumeration | Bits | Values |
| --- | --- | --- |
| [ComparisonEntry.StateType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.DataModelu~Eplan.EplApi.DataModel.Revisions.ComparisonEntry+StateType.html) | no | Added 0, Deleted 1, Changed 2, Unchanged 3 (result of a revision comparison) |

### Eplan.EplApi.EServices

| Enumeration | Bits | Values |
| --- | --- | --- |
| [IMessage.Classification](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.IMessage+Classification.html) | no | Unknown -1, Hint 0, Warning 1, Error 2 (severity of a check message) |
| [IMessage.ProjectMessageCreationType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.IMessage+ProjectMessageCreationType.html) | no | Undefined 0, Online 1, Offline 2, Explicit 3 (how a message was produced) |
| [IMessage.Region](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.IMessage+Region.html) | no | Unknown 0, Terminals 1, Plugs 2, Cables 3, PLCBus 4, Connections 5, Devices 7, ForeignLanguages 8, CrossReferences 10, InterruptionPoints 11, PanelLayout2D 12, PartsData 13, Macro 14, Reports 15, BlackBoxes 16, DeviceTags 17, Eplan5Imports 18, Eplan21Imports 19, ProjectCompare 20, PlaceholderObject 21, Others 22, Fluid 24, ProjectSettings 25, MountingLayout3D 26, Topology 27, PrePlanning 28, PrePlanningDepth 29, Subprojects 30, DrillingPattern 32, Harness 33, PartMasterData 502, Externals 999 (area of a check message) |
| [IVerificationBase.Permission](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.IVerificationBase+Permission.html) | no | NoExecutionPermitted 0, OfflineOnlyPermitted 1, OnlineOfflinePermitted 2, RestrictivePermitted 3 (which check runs may be run) |
| [IVerificationBase.VerificationState](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.IVerificationBase+VerificationState.html) | no | NoExecutionState 0, OfflineOnlyState 1, OnlineOfflineState 2, RestrictiveState 3 |
| [Message.MessageStateType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.Message+MessageStateType.html) | no | ModuleSpecific 0, None 1 |
| [SubProject.SubProjectStatus](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.SubProject+SubProjectStatus.html) | no | Unknown 0, WorkingSectionOverlaps 1, SubProjectStored 2, SubProjectFiledOff 3, SubProjectNotEditable 4, Revisioned 5 |

### Eplan.EplApi.EServices.Ged

| Enumeration | Bits | Values |
| --- | --- | --- |
| [MouseCursorType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.Ged.MouseCursorType.html) | no | Undefined 0, Arrow 1, IBeam 2, Wait 3, Cross 4, UpArrow 5, Size 6, Icon 7, SizeNWSE 8, SizeNESW 9, SizeWE 10, SizeNS 11, SizeALL 12, NO 13, Hand 14 |
| [RequestCode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.Ged.RequestCode.html) | yes ([Flags]) | Nothing 0, Stop 1, Select 2, NoMultiSelect 4, NoPreselect 8, Point 16, Drag 32, NoCrossCursor 64, Length 128, Angle 256, Abort 512, Success 1024, Highlite 2048, CallDefaultFunction 4096, Restart 8192, AutoConnection 16384, Internal1 32768, AllowEmptySelection 65536, SystemDrag 131072, AllowProgress 262144, IgnoreGroup 524288, Edge 1048576, Face 2097152, Internal2 4194304, Reserved1 8388608, InputFinish 16777216, Reserved2 33554432, NoCommandLine 67108864, Wait 134217728, Vertex 268435456 (options of an interactive input request in the graphical editor) |
| [SnapTypes](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.EServicesu~Eplan.EplApi.EServices.Ged.SnapTypes.html) | no mark; single bits | NoSnapType 0, End 1, Mid 2, Perpendicular 4, Center 8, Intersection 16, InsertionPos 32, Axis 64, Text 128, ReserveSnap 256, PriorInsertionPos 512, Tangent 1024, Virtual 2048, PointMate 4096, CustomSnap 16384 |

### Eplan.EplApi.Gui

| Enumeration | Bits | Values |
| --- | --- | --- |
| [CommandIcon](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Guiu~Eplan.EplApi.Gui.CommandIcon.html) | no | 232 members, values 0 to 231 (icons of the built-in command set; names such as Circle_0 to Circle_9 = 0 to 9, Diamond_0 to 9 = 20 to 29, Hexagon_0 to 9 = 30 to 39, Eplan 93, Application 102, FluidDrive 103, FluidFilter 104, FluidMeasuringDevice 105, FluidSensor 106, FluidValve 107, FluidPowerArea 108, Accumulator 159, Amplifier 160 and further symbol icons to 185, flags Flag_AU 186 to Flag_ZH 231 for language pairs). 132 members beyond the first 100 alphabetical ones not read |
| [RibbonTab.DefaultRibbonTabs](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Guiu~Eplan.EplApi.Gui.RibbonTab+DefaultRibbonTabs.html) | no | Start 1, Insert 2, Edit 3, View 4, Devices 5, Connections 6, Tools 7, Preplanning 8, Masterdata 9, Pulse 10, File 11, AdditionalTools 12 |

### Eplan.EplApi.HEServices

| Enumeration | Bits | Values |
| --- | --- | --- |
| [Backup.Amount](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Backup+Amount.html) | no | All 0, Min 1 |
| [Backup.MasterDataType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Backup+MasterDataType.html) | no | Symbols 1, Macros 2, Forms 3, Articles 4, Languages 5, StandardSheet 6, StationData 7, BaseProject 8, ProjectTemplate 9, Outline 10 |
| [Backup.Type](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Backup+Type.html) | no | MakeBackup 0, SourceOut 1, Archive 2, CreateBase 5 |
| [ChangeOfStandard.RotationAndFlipping](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ChangeOfStandard+RotationAndFlipping.html) | no | Rotate0NoFlip 0, Rotate90AndFlip 1, Rotate270AndFlip 2 |
| [ConnectionService.Align](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ConnectionService+Align.html) | no | All 0, OnlyForWirnum 1, CanHaveDesignation 2 |
| [ConnectionService.AvoidIdenticalDesignations](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ConnectionService+AvoidIdenticalDesignations.html) | no | None 0, InSelection 1, InWholeProject 2, InEachResetRange 3 |
| [ConnectionService.Deletion](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ConnectionService+Deletion.html) | no | Designations 0, ConnectionDefinitionPoints 1, DesignationsAndCDPs 2 |
| [ConnectionService.DesignateOverwrition](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ConnectionService+DesignateOverwrition.html) | no | All 0, ExceptManuals 1, None 2 (which existing connection designations a run overwrites) |
| [ConnectionService.PWMachineType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ConnectionService+PWMachineType.html) | no | Metzner 0, Cadcabel 1, Komax 2, Pwa 3, Schleuniger 5, ListOfWires 6, WireTerminal 7 (wire processing machine output formats) |
| [ConnectionService.Visibility](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ConnectionService+Visibility.html) | no | DoNotChange 0, All 1, OncePerPageAndExtent 2 |
| [ConnectionService3D.BundleCriteria](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ConnectionService3D+BundleCriteria.html) | yes ([Flags]) | Group 1, DTSource 2, DTDest 4, Net 8, Number 16, Diameter 32, MountingArea 64, ConnDesignation 128, ConnDescription 256, ContactDescription 512, Type 1024, ArticleNo 2048 (what 3D connections must share to be bundled) |
| [ConnectionService3D.BundleOptions](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ConnectionService3D+BundleOptions.html) | no mark | OrderByCabinet 1 |
| [ConnectionService3D.ImportMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ConnectionService3D+ImportMode.html) | yes ([Flags]) | Create 1, Change 2, Delete 4 |
| [CoordinateService.CoordinateSystems](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.CoordinateService+CoordinateSystems.html) | no | GRAPHIC 0, ELECTRO 1, FLUID 2, PROCESS 3 (names `COORDSYSTEM_*`; the four coordinate spaces of a page) |
| [DeviceService.Format](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.DeviceService+Format.html) | no | XML 0, CSV 1, TXT 2, CSV_COMMA_SEP 3 |
| [DeviceService.ImportMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.DeviceService+ImportMode.html) | yes ([Flags]) | Create 1, Change 2, Delete 4 |
| [DeviceService.TerminalStripSortMethods](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.DeviceService+TerminalStripSortMethods.html) | no | Default 0, Numeric 1, AlphaNumeric 2, Position 3, ExtCable 4, Bridges 5, WriteSortIdToAll 6 |
| [Export.Compression](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Export+Compression.html) | no | LZW 0, RLE 1, None 2, CCITT3 3, CCITT4 4 (TIFF compression) |
| [Export.DegreeOfColor](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Export+DegreeOfColor.html) | no | BlackAndWhite 0, GreyLevel 1, Color 2, FromScheme 3, WhiteInverted 4 |
| [Export.Format](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Export+Format.html) | no | BMP 0, TIF 1, GIF 2, PNG 3, JPG 4 (picture export formats) |
| [HarnessService.FilterMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.HarnessService+FilterMode.html) | no | HarnessRelated 0, HarnessAll 1, HarnessSelection 2 |
| [HarnessService.ImportMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.HarnessService+ImportMode.html) | yes ([Flags]) | Create 1, Change 2, Delete 4 |
| [Import.Enums.Graphics3DFormat](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Import+Enums+Graphics3DFormat.html) | no | STEP 0, JT 1 |
| [Insert.MoveKind](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Insert+MoveKind.html) | no | Absolute 1, Relative 2 |
| [Insert3D.MoveKind](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Insert3D+MoveKind.html) | no | Absolute 1, Relative 2 |
| [MountingPanelService.NumberingDirection](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.MountingPanelService+NumberingDirection.html) | no | Default 0, Horizontal 1, Vertical 2 |
| [PartsService.AuthenticationType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.PartsService+AuthenticationType.html) | no | WindowsAuthentication 0, SQLServer 1 |
| [PartsService.Format](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.PartsService+Format.html) | no | XML 0, CSV 1 |
| [PartsService.ImportIdentifier](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.PartsService+ImportIdentifier.html) | no | PartNumber 0, UniqueId 1, UniqueIdOptPartNumber 2 (key used to match records on import) |
| [PartsService.ImportMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.PartsService+ImportMode.html) | no | AppendNewRecords 0, UpdateExistingRecords 1, UpdateAndAppend 2 |
| [PartsService.PartsDatabaseType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.PartsService+PartsDatabaseType.html) | no | EPLAN 0, SQL 1 |
| [Placement3DService.AlignmentDirection](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Placement3DService+AlignmentDirection.html) | no | MoveLeftInGroup 0, MoveRightInGroup 1, MoveLeft 2, MoveRight 3 |
| [PlcService.ImportMatch](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.PlcService+ImportMatch.html) | no | Id 0, Name 1, Nothing 2 |
| [PlcService.Sorting](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.PlcService+Sorting.html) | no | Graphical 0, ChanelDesignation 1 (spelled so), ConnectionPointDesignation 2 |
| [ProjectManagement.AuthenticationType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ProjectManagement+AuthenticationType.html) | no | WindowsAuthentication 0, SQLServer 1 |
| [ProjectManagement.DatabaseType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ProjectManagement+DatabaseType.html) | no | EPLAN 0, SQL 1 |
| [ProjectManagement.SynchronizationMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.ProjectManagement+SynchronizationMode.html) | no | Complete 1, Update 2 |
| [Renumber.Enums.DeviceTags](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+DeviceTags.html) | yes (page: combinable with logical or) | PostNumerate 1, OmitNumeratedBySPS 2, NumerateCables 4 |
| [Renumber.Enums.DeviceTagsWithPLCOverwrition](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+DeviceTagsWithPLCOverwrition.html) | no | All 0, MarkedAsNumeratedByPLC 1, PostNumeration 2 |
| [Renumber.Enums.Extent](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+Extent.html) | no | Selected 0, AllSelectedTerminalStrips 1 |
| [Renumber.Enums.MultipleTerminals](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+MultipleTerminals.html) | no | DontModify 0, NumberSame 1, NumberIndividually 2 |
| [Renumber.Enums.NumberingDirection3D](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+NumberingDirection3D.html) | no | Automatic 1, Succession 2 |
| [Renumber.Enums.Parts](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+Parts.html) | yes (page: combinable with logical or) | DeviceTagsWithoutPartNumber 1, ClampParts 2, CableParts 4, ConnectionParts 8, CableProjectParts 16, PinAndJackParts 32, BusBarConnectorParts 64 |
| [Renumber.Enums.PlugsSequence](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+PlugsSequence.html) | no | Collector 0, Page 1, Cable 2 |
| [Renumber.Enums.SubPages](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+SubPages.html) | no | Retain 0, ConsecutiveNumbering 1, ConvertIntoMainPages 2 |
| [Renumber.Enums.TerminalsPotential](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+TerminalsPotential.html) | no | IgnoreNumbering 0, PositionKeep 1, Numbering 2 |
| [Renumber.Enums.TerminalsSequence](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+TerminalsSequence.html) | no | Collector 0, Page 1, Cable 2, Level 3 |
| [Renumber.Enums.TerminalsWithAlphabeticalCharacters](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Renumber+Enums+TerminalsWithAlphabeticalCharacters.html) | no | DontModify 0, KeepAlphabeticalElements 1, Number 2 |
| [Revision.DeleteRevisionMarkersPropComp](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Revision+DeleteRevisionMarkersPropComp.html) | no | RevisionMarkers 1, RevisionDataPropertyComparison 2 |
| [Search.Settings](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Search+Settings.html) | no | CaseSensitive 0, WholeTexts 1, DeviceTag 2, AllProperties 3, Texts 4, PageData 5, ProjectData 6, LogicPages 7, GraphicPages 8, EvalutionPages 9 (spelled so), NotPlaced 10, Placeholders 11, InstallationSpaces 12 |
| [Synchronize.StoreMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Synchronize+StoreMode.html) | no | AppendNew 0, OverwriteExisting 1, OverwriteExistingAndAppendNew 2 |
| [Transformation.PositionMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Transformation+PositionMode.html) | no | Center 0, LowerLeft 1, Manual 2 |
| [Transformation.ScalingMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Transformation+ScalingMode.html) | no | Automatic 0, None 1, Manual 2 |
| [Translate.AuthenticationType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Translate+AuthenticationType.html) | no | WindowsAuthentication 0, SQLServer 1 |
| [Translate.DatabaseType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.HEServicesu~Eplan.EplApi.HEServices.Translate+DatabaseType.html) | no | EPLAN 0, SQL 1 |

### Eplan.EplApi.MasterData

| Enumeration | Bits | Values |
| --- | --- | --- |
| [IMDMessage.Classification](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.IMDMessage+Classification.html) | no | Unknown -1, Hint 0, Warning 1, Error 2 |
| [IMDMessage.VerificationState](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.IMDMessage+VerificationState.html) | no | NoExecutionState 0, OfflineOnlyState 1 (the page listed only these two; the 2027 page of `IVerificationBase.VerificationState` has four, so a fetch summary may have cut the rest: not confirmed) |
| [MDAccessoryPlacementPosition.BasePoint](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDAccessoryPlacementPosition+BasePoint.html) | no | 125 members: Undefined 0; FrameProfile / HousingExterior / HousingInterior corners as Down\\|Up(Top) x Left\\|Right x Front\\|Back: FrameProfile 1 to 8, HousingExterior 9 to 16, HousingInterior 17 to 24 (the page spells two names HousingInteriorTop... and HousingIneriorTopRightFront); UserSupplementaryPoint1 to 100 = 25 to 124. Here Back replaces the Rear of `BasePointMate.Enums.Name` and each pair is ordered Front before Back (Front odd, Back even) |
| [MDConnectionPointPosition.ConnectionPointDirection](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDConnectionPointPosition+ConnectionPointDirection.html) | no | Automatic 0, Up 1, Down 2, Left 3, Right 4 |
| [MDContourElement.ContureType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDContourElement+ContureType.html) | no | Line 0, Arc 1 (spelled Conture) |
| [MDDrillingPosition.DrillingSubType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDDrillingPosition+DrillingSubType.html) | no mark; 3 = 1 + 2 | Undefined 0, Angular 1, SlantedEdge 2, Rounded 3 |
| [MDDrillingPosition.DrillingType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDDrillingPosition+DrillingType.html) | no | Undefined 0, Drill 1, Thread 2, Rectangular 3, Oblonghole 4, Hexagon 5, Octagon 6, FreeOutline 7 |
| [MDFunctionTemplatePosition.TerminalFunctionType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDFunctionTemplatePosition+TerminalFunctionType.html) | no | Common 0, Disconnect 1, Switch 2, Diode 3, Fuse 4, Resistor 5 |
| [MDObjectFilter.CompareOperator](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDObjectFilter+CompareOperator.html) | no | Equal 0, Greater 1, Less 2, GreaterEqual 3, LessEqual 4, NotEqual 5 (names `Operator<Name>`) |
| [MDPartLockedMountingAreaPosition.LockedMountingAreaType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartLockedMountingAreaPosition+LockedMountingAreaType.html) | no | LockedForPlacing 0, LockedForDrilling 1 |
| [MDPartsDatabase.DataFormat](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsDatabase+DataFormat.html) | no | XML 0, EDZ 1 |
| [MDPartsDatabase.ImportIdentifier](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsDatabase+ImportIdentifier.html) | no | PartNumber 0, UniqueId 1, UniqueIdOptPartNumber 2 |
| [MDPartsDatabase.ImportMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsDatabase+ImportMode.html) | no | AppendNewRecords 0, UpdateExistingRecords 1, UpdateAndAppend 2, ReplaceAndAppend 3 |
| [MDPartsDatabase.MDPartsDatabaseType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsDatabase+MDPartsDatabaseType.html) | no | INVALID -1, EPLAN 0, SQL_SERVER 2 |
| [MDPartsDatabaseItem.Enums.ProductGroup](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsDatabaseItem+Enums+ProductGroup.html) | no | 121 members, family prefix + name: Invalid -1, Undefined 0, Common 1, Several 17. Electrical: Relay 2, Terminal 3, Plug 4, Converter 5, Safetydevices 6, Semiconductor 7, Signaldevice 8, Motor 9, Measuringdevice 10, Resistor 11, Switch 12, Transformer 13, Modulator 14, Electromechanicdevices 15, Specialcomponents 16, Condenser 18, Digitalelement 19, Generator 20, Inductivity 21, Amplifier 22, Heavycurrentswitch 23, Filter 24, Transmissionpath 25, Plc 26, CableConnection 29, DistributionBox 99, Wire 100, MountingPanel 101, Heating 102, Lamp 103, Rectifier 107, Break 108, Coupling 109, Valve 110, ConnectionSplicer 129. Fluid: AggregatePlant 30, Drive 32, Drivemotor 33, Filter 34, Controlterminal 35, Coupling 36, Pipingsystem 37, Testport 38, Measuringdevice 39, Pump 40, Signalsensor 41, Specialcomponent 42, Accumulator 43, Valve 44, Heatexchanger 46, Accessories 47, Connectionplate 48, Heating 104, Cylinder 105, Break 106, Pressureintesifier 111, Separator 112, Signaldevice 115, LinesConduits 128, ConnectionSplicer 130. Mechanics: Housing 49, HousingaccessoriesOut 50, HousingaccessoriesIn 51, Locksystem 52, Cableduct 53, Busbar 54, Cabinet 55, UserdefinedRail 116, 19inchSystem 117, RoutingPathTopology 118, RoutingPointTopology 119, RoutingAccessories 125, HookUp 126. Process: FumeChamber 56, Electrolysiscell 57, Storage 58, Chimney 59, Mainengine 61, Lockarmature 62, Threewayarmature 63, Backstrokearmature 64, Vessel 65, VesselTerminal 66, Separator 67, Filter 68, Sieve 69, Conveyor 70, Hoister 71, Transporter 72, VesselCoating 73, VellelPipequeue 74, Steamboiler 75, Cooler 76, Oven 77, Dryer 78, Evaporator 79, Heatexchanger 80, Kneader 81, Mixer 82, Stirer 83, Compressor 84, Pump 85, Vacuumpump 86, Ventilator 87, Piping 89, Centrifuge 91, Measuring 92, Scales 93, Form 94, Inspector 95, Sorter 96, Hackler 97, Allocator 98, Distributer 113, Accessories 114, Pipingsystem 121, LinesConduits 127 |
| [MDPartsDatabaseItem.Enums.ProductSubGroup](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsDatabaseItem+Enums+ProductSubGroup.html) | no | 191 members, values -1 (Invalid) to 230; names `<Trade><Kind>` such as Common 1, ElectricalContactor 2, ElectricalAuxiliaryblock 3, ElectricalMountingrail 5, ElectricalEndangle 6, ElectricalFollowinglabel 8, ElectricalCrossconnector 10, ElectricalCover 12, ElectricalEnd 13, ElectricalPartition 14, ElectricalPinhousing 15, ElectricalConnectoraccessories 16, ElectricalConnectionarticleSource 19, ElectricalConnectionarticleTarget 20, ElectricalPlcInputcardAnalog 152, ElectricalPlcInputcardDigital 153, ElectricalCablePreFabricated 184, ElectricalDisplay 185, ElectricalPilotLamp 186, ElectricalMeasurementWriter 187, ElectricalFuSafetySwitch 189, ElectricalFiSafetySwitch 190, ElectricalOverload 194, ElectricalLimitedValueSwitch 205, ElectricalLightBarrier 206, ElectricalGenerator 209, ElectricalJackInset 215, ElectricalAttachmentNut 220, ElectricalCrimpcontact 229, ElectricalContactInset 230 (30 of 191 members read, alphabetical; the rest not read) |
| [MDPartsDatabaseItem.Enums.ProductTopGroup](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsDatabaseItem+Enums+ProductTopGroup.html) | no | Invalid -1 (spelled Invaild), Undefined 0, Electric 1, Fluid 2, Mechanic 3, Process 4 (trade of a part) |
| [MDPartsDatabaseItem.Enums.Type](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsDatabaseItem+Enums+Type.html) | no | Undefined 0, Component 1, Assembly 4, Module 5, Construction 6, ConnectionPointInfo 7, Customer 11, Manufacturer 12, AccessoryList 13, AccessoryPlacement 14, SupplementalPart 16 |
| [MDPartsManagement.DataSourceState](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsManagement+DataSourceState.html) | no | Default 0, SQL_Server 1, API 2, Connected2eStock 3, ReadOnly 4, NotConnected 5, Connected2Cloud 6 |
| [MDPartsManagement.ImportIdentifier](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsManagement+ImportIdentifier.html) | no | PartNumber 0, UniqueId 1, UniqueIdOptPartNumber 2 |
| [MDPartsManagement.ImportMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPartsManagement+ImportMode.html) | no | AppendNewRecords 0, UpdateExistingRecords 1, UpdateAndAppend 2, ReplaceAndAppend 3 |
| [MDPropertyDefinition.MDPropertyType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDPropertyDefinition+MDPropertyType.html) | no | Undefined 0, Bool 1, Long 4, Double 6, String 7, Point 13, Time 14, MultilangString 15, ValueWithUnit 26 |
| [MDSymbolLibrary.Mode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDSymbolLibrary+Mode.html) | no | ReadOnly 1, Exclusive 3 |
| [MDUserDefinedPropertyDefinition.Enums.CategoryType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDUserDefinedPropertyDefinition+Enums+CategoryType.html) | no | same 33 values as `UserDefinedPropertyDefinition.Enums.CategoryType`: Data 1 to BusData 40 (page read) |
| [MDUserDefinedPropertyDefinition.Enums.ClientType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDUserDefinedPropertyDefinition+Enums+ClientType.html) | no | ArticleReference 68, Article 117 |
| [MDUserDefinedPropertyDefinition.Enums.InputAidType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDUserDefinedPropertyDefinition+Enums+InputAidType.html) | no | TypeBool 1000, TypeYesNo 1001, TypeOnOff 1002, TypeTrueFalse 1003, TypeInOut 1004, TypeLong 2000, TypeUnsignedLong 2001, TypeDouble 3000, Date 4001, DateTime 4002, SelectionList 5000, SelfExtendingSelectionList 5101, SingleLanguageSelfExtendingSelectionList 5102, TypeMultiLanguageSelectionList 5201, TypeSingleLanguageSelectionList 5202, TypeSingleLanguageFreeInput 8000, FreeInput 9000 |
| [MDUserDefinedPropertyDefinition.Enums.UnitGroup](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.MasterDatau~Eplan.EplApi.MasterData.MDUserDefinedPropertyDefinition+Enums+UnitGroup.html) | no | same 39 values as Base `UnitGroup`, except member 34 is named Percent (Base: Percentage) |

### Eplan.EplApi.System

| Enumeration | Bits | Values |
| --- | --- | --- |
| [EplApplication.LicenseRuntimeCheckCommands](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Systemu~Eplan.EplApi.System.EplApplication+LicenseRuntimeCheckCommands.html) | no | Cancel 2, Retry 4 |
| [EplApplication.LicenseRuntimeCheckModes](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Systemu~Eplan.EplApi.System.EplApplication+LicenseRuntimeCheckModes.html) | no | TryCancel 0, Cancel 1 |
| [EplApplication.PartsDatabaseItemType](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Systemu~Eplan.EplApi.System.EplApplication+PartsDatabaseItemType.html) | no | Undefined 0, Component 1, Assembly 4, Module 5, Construction 6, ConnectionPointInfo 7, Customer 11, Manufacturer 12, AccessoryList 13, AccessoryPlacement 14 (as `MDPartsDatabaseItem.Enums.Type` without SupplementalPart) |
| [EplApplication.QuietModes](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.EplApi.Systemu~Eplan.EplApi.System.EplApplication+QuietModes.html) | no | ShowAllDialogs 0, ShowNoDialogs 1, ShowSomeDialogs 2 |

### Eplan.IdentityClient

| Enumeration | Bits | Values |
| --- | --- | --- |
| [ApplicationMode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.IdentityClient.Types~Eplan.IdentityClient.ApplicationMode.html) | no | Interactive 0, Batch 1 |
| [IdentityStatusCode](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.IdentityClient.Types~Eplan.IdentityClient.IdentityStatusCode.html) | no | Failed -1, Success 0, Offline 1, SignInRequired 2, NoAuthentication 3, ConnectionError 4, UnknownError 5, ClientError 6, ServerError 7, IdentityClientNotInitialized 11, UnknownException 12, TimeOut 13, MemoryMappedFileCreationFailed 14, MutexCreationFailed 15, WriteDataIntoSharedMemoryFailed 16, ReadDataFromSharedMemoryFailed 17, UnexpectedException 18, UnsupportedCall 19, IdentityClientProcessCreationFailed 20, IdentityClientProcessCallFailed 21, InvalidSharedMemoryData 22, UserProfileError 23, AuthenticationInterfaceCouldNotBeInitialized 24, TokenManagementInterfaceCouldNotBeInitialized 25, ClientIdNotRegistered 26, AuthDataEmpty 27, InitCefFailed 28 |

### Eplan.IdentityClient.Authentification

| Enumeration | Bits | Values |
| --- | --- | --- |
| [EplanCloudAppNames](https://www.eplan.help/en-us/Infoportal/Content/api/2027/Eplan.IdentityClient.Authentification~Eplan.IdentityClient.Authentification.EplanCloudAppNames.html) | no | DataPortal 0, EplanCloud 1, EplanPlatform 2, eLinks 3, Partsmanagement 4, FileStoreReferenceClient 7, PartStorePlatformClient 9 |

## Property ID lists

The 69 items named `Properties.<Class>` are not value enumerations: each lists the property IDs of one object class
(for example `Properties.Article`). They belong to [11-properties.md](11-properties.md) and are not repeated here.
Counts by namespace: `Eplan.EplApi.DataModel` 65, `Eplan.EplApi.MasterData` 4.

## Not confirmed

- Whether any enumeration without a visible Flags attribute is meant as a bit field: the pages only show the declaration.
  The Bits column says `no` for those; the cases where the values are single bits (`WriteProtectionKind`,
  `TextDockingDirection`, `SnapTypes`, `Renumber.Enums.DeviceTags` and `Renumber.Enums.Parts`, the last two documented as
  combinable with logical or) are named in the cell.
- `Base.Unit`: only the first 80 of 354 members (alphabetical) were read; the rule value = group number x 256 + index
  was checked on those only.
- `Gui.CommandIcon`: only the first 100 of 232 members were read; the remaining 132 are not listed.
- `MDPartsDatabaseItem.Enums.ProductSubGroup`: only 30 of 191 members were read.
- `IMDMessage.VerificationState`: the fetch returned two members; its sibling `IVerificationBase.VerificationState` has
  four. Possibly cut by the page summary.
- `ApplicationFramework.LicenseOptions`: not read beyond the first 100 000 characters (see above).
- `DataModel.Project.FunctionGroup` and `ConnectionService.PWMachineType` have gaps in their values (for example 4 is
  missing from `PWMachineType`): not checked whether a member was left out of the page.
- The 2026 API reference (RAG tool) was not needed: no 2027 page failed to load.
