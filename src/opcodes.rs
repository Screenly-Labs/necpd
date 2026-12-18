//! Opcode numbers and lookup tables from NEC's external control
//! reference, as published in `nec_pd_sdk/constants.py` of
//! <https://github.com/NECDisplaySolutions/necpdsdk> (MIT, (C) 2016-18 NEC
//! Display Solutions, Ltd.; see `data/LICENSE-necpdsdk.txt`). Names keep
//! the SDK's spelling, minus the `OPCODE_` prefix, so the two can be
//! cross-referenced.
#![allow(clippy::unreadable_literal)]

/// Parameter opcode for Reset / Factory Reset.
pub const RESET__FACTORY_RESET: u16 = 0x0004;
/// Parameter opcode for Reset / Geometry Reset.
pub const RESET__GEOMETRY_RESET: u16 = 0x0006;
/// Parameter opcode for Reset / Color Reset.
pub const RESET__COLOR_RESET: u16 = 0x0008;
/// Parameter opcode for Adjust / Clock.
pub const ADJUST__CLOCK: u16 = 0x000E;
/// Parameter opcode for Picture / Brightness.
pub const PICTURE__BRIGHTNESS: u16 = 0x0010;
/// Parameter opcode for Picture / Contrast.
pub const PICTURE__CONTRAST: u16 = 0x0012;
/// Parameter opcode for Picture / Color / Select Color Preset.
pub const PICTURE__COLOR__SELECT_COLOR_PRESET: u16 = 0x0014;
/// Parameter opcode for Picture / Color / Gain / Red Gain.
pub const PICTURE__COLOR__GAIN__RED_GAIN: u16 = 0x0016;
/// Parameter opcode for Picture / Color / Gain / Green Gain.
pub const PICTURE__COLOR__GAIN__GREEN_GAIN: u16 = 0x0018;
/// Parameter opcode for Picture / Color / Gain / Blue Gain.
pub const PICTURE__COLOR__GAIN__BLUE_GAIN: u16 = 0x001A;
/// Parameter opcode for Adjust / Auto Setup.
pub const ADJUST__AUTO_SETUP: u16 = 0x001E;
/// Parameter opcode for Adjust / H Position.
pub const ADJUST__H_POSITION: u16 = 0x0020;
/// Parameter opcode for Adjust / V Position.
pub const ADJUST__V_POSITION: u16 = 0x0030;
/// Parameter opcode for Adjust / Clock Phase.
pub const ADJUST__CLOCK_PHASE: u16 = 0x003E;
/// Parameter opcode for Picture / Color / Color Temp.
pub const PICTURE__COLOR__COLOR_TEMP: u16 = 0x0054;
/// Parameter opcode for Input.
pub const INPUT: u16 = 0x0060;
/// Parameter opcode for Audio / Audio Volume.
pub const AUDIO__AUDIO_VOLUME: u16 = 0x0062;
/// Parameter opcode for OSD / OSD Language.
pub const OSD__OSD_LANGUAGE: u16 = 0x0068;
/// Parameter opcode for Picture / Color / Saturation.
pub const PICTURE__COLOR__SATURATION: u16 = 0x008A;
/// Parameter opcode for TV Channel.
pub const TV_CHANNEL: u16 = 0x008B;
/// Parameter opcode for Picture / Sharpness.
pub const PICTURE__SHARPNESS: u16 = 0x008C;
/// Parameter opcode for Audio / Mute.
pub const AUDIO__MUTE: u16 = 0x008D;
/// Parameter opcode for Audio / Audio Treble.
pub const AUDIO__AUDIO_TREBLE: u16 = 0x008F;
/// Parameter opcode for Picture / Color / Tint.
pub const PICTURE__COLOR__TINT: u16 = 0x0090;
/// Parameter opcode for Audio / Audio Bass.
pub const AUDIO__AUDIO_BASS: u16 = 0x0091;
/// Parameter opcode for Picture / Black Level.
pub const PICTURE__BLACK_LEVEL: u16 = 0x0092;
/// Parameter opcode for Audio / Audio Balance.
pub const AUDIO__AUDIO_BALANCE: u16 = 0x0093;
/// Parameter opcode for Audio / Audio Channel Mode.
pub const AUDIO__AUDIO_CHANNEL_MODE: u16 = 0x0094;
/// Parameter opcode for Picture / Color / 6 Axis Color Red.
pub const PICTURE__COLOR__6_AXIS_COLOR_RED: u16 = 0x009B;
/// Parameter opcode for Picture / Color / 6 Axis Color Yellow.
pub const PICTURE__COLOR__6_AXIS_COLOR_YELLOW: u16 = 0x009C;
/// Parameter opcode for Picture / Color / 6 Axis Color Green.
pub const PICTURE__COLOR__6_AXIS_COLOR_GREEN: u16 = 0x009D;
/// Parameter opcode for Picture / Color / 6 Axis Color Cyan.
pub const PICTURE__COLOR__6_AXIS_COLOR_CYAN: u16 = 0x009E;
/// Parameter opcode for Picture / Color / 6 Axis Color Blue.
pub const PICTURE__COLOR__6_AXIS_COLOR_BLUE: u16 = 0x009F;
/// Parameter opcode for Picture / Color / 6 Axis Color Magenta.
pub const PICTURE__COLOR__6_AXIS_COLOR_MAGENTA: u16 = 0x00A0;
/// Parameter opcode for Settings.
pub const SETTINGS: u16 = 0x00B0;
/// Parameter opcode for Monitor Type (read only).
pub const MONITOR_TYPE_READ_ONLY: u16 = 0x00B6;
/// Parameter opcode for Power Mode (read only).
pub const POWER_MODE_READ_ONLY: u16 = 0x00D6;
/// Parameter opcode for Scan Mode (VESA).
pub const SCAN_MODE: u16 = 0x00DA;
/// Parameter opcode for VCP Version (read only).
pub const VCP_VERSION_READ_ONLY: u16 = 0x00DF;
/// Parameter opcode for Power Save.
pub const POWER_SAVE: u16 = 0x00E1;
/// Parameter opcode for Total Operating Time (30 min) (read only).
pub const TOTAL_OPERATING_TIME_30_MIN_READ_ONLY: u16 = 0x00FA;
/// Parameter opcode for Key Lock.
pub const KEY_LOCK: u16 = 0x00FB;
/// Parameter opcode for OSD / OSD Turn Off Delay.
pub const OSD__OSD_TURN_OFF_DELAY: u16 = 0x00FC;
/// Parameter opcode for Operating Time On (30 min) (read only).
pub const OPERATING_TIME_ON_30_MIN_READ_ONLY: u16 = 0x00FF;
/// Parameter opcode for Picture / Picture Mode.
pub const PICTURE__PICTURE_MODE: u16 = 0x021A;
/// Parameter opcode for Picture / Color / Color.
pub const PICTURE__COLOR__COLOR: u16 = 0x021F;
/// Parameter opcode for Picture / Noise Reduction.
pub const PICTURE__NOISE_REDUCTION: u16 = 0x0220;
/// Parameter opcode for Color System.
pub const COLOR_SYSTEM: u16 = 0x0221;
/// Parameter opcode for Picture / Film Mode.
pub const PICTURE__FILM_MODE: u16 = 0x0223;
/// Parameter opcode for Scan Conversion.
pub const SCAN_CONVERSION: u16 = 0x0225;
/// Parameter opcode for Picture / Noise Reduction Level.
pub const NOISE_REDUCTION: u16 = 0x0226;
/// Parameter opcode for Off Timer (hours).
pub const OFF_TIMER_HOURS: u16 = 0x022B;
/// Parameter opcode for Audio / MTS Audio.
pub const AUDIO__MTS_AUDIO: u16 = 0x022C;
/// Parameter opcode for Auto Brightness.
pub const AUTO_BRIGHTNESS: u16 = 0x022D;
/// Parameter opcode for Audio / Audio Input.
pub const AUDIO__AUDIO_INPUT: u16 = 0x022E;
/// Parameter opcode for Reset / Sound Reset.
pub const RESET__SOUND_RESET: u16 = 0x0231;
/// Parameter opcode for Audio / Surround Sound.
pub const AUDIO__SURROUND_SOUND: u16 = 0x0234;
/// Parameter opcode for OSD / OSD H Position.
pub const OSD__OSD_H_POSITION: u16 = 0x0238;
/// Parameter opcode for OSD / OSD V Position.
pub const OSD__OSD_V_POSITION: u16 = 0x0239;
/// Parameter opcode for OSD / Information OSD.
pub const OSD__INFORMATION_OSD: u16 = 0x023D;
/// Parameter opcode for Monitor ID.
pub const MONITOR_ID: u16 = 0x023E;
/// Parameter opcode for IR Control.
pub const IR_CONTROL: u16 = 0x023F;
/// Parameter opcode for Input Detect.
pub const INPUT_DETECT: u16 = 0x0240;
/// Parameter opcode for OSD / OSD Rotation.
pub const OSD__OSD_ROTATION: u16 = 0x0241;
/// Parameter opcode for Adjust / H Resolution.
pub const ADJUST__H_RESOLUTION: u16 = 0x0250;
/// Parameter opcode for Adjust / V Resolution.
pub const ADJUST__V_RESOLUTION: u16 = 0x0251;
/// Parameter opcode for Picture / Gamma.
pub const PICTURE__GAMMA: u16 = 0x0268;
/// Parameter opcode for Adjust / Aspect / Zoom H Expansion.
pub const ADJUST__ASPECT__ZOOM_H_EXPANSION: u16 = 0x026C;
/// Parameter opcode for Adjust / Aspect / Zoom V Expansion.
pub const ADJUST__ASPECT__ZOOM_V_EXPANSION: u16 = 0x026D;
/// Parameter opcode for Adjust / Aspect / Zoom.
pub const ADJUST__ASPECT__ZOOM: u16 = 0x026F;
/// Parameter opcode for Adjust / Aspect / Aspect.
pub const ADJUST__ASPECT__ASPECT: u16 = 0x0270;
/// Parameter opcode for PIP / PIP Size.
pub const PIP__PIP_SIZE: u16 = 0x0271;
/// Parameter opcode for PIP / PIP Mode.
pub const PIP__PIP_MODE: u16 = 0x0272;
/// Parameter opcode for PIP / PIP Input (Sub Input).
pub const PIP__PIP_INPUT_SUB_INPUT: u16 = 0x0273;
/// Parameter opcode for PIP / PIP H Position.
pub const PIP__PIP_H_POSITION: u16 = 0x0274;
/// Parameter opcode for PIP / PIP V Position.
pub const PIP__PIP_V_POSITION: u16 = 0x0275;
/// Parameter opcode for Still Capture.
pub const STILL_CAPTURE: u16 = 0x0276;
/// Parameter opcode for Select Temperature Sensor.
pub const SELECT_TEMPERATURE_SENSOR: u16 = 0x0278;
/// Parameter opcode for Read Temperature Sensor (read only).
pub const READ_TEMPERATURE_SENSOR_READ_ONLY: u16 = 0x0279;
/// Parameter opcode for Fan / Fan Select.
pub const FAN__FAN_SELECT: u16 = 0x027A;
/// Parameter opcode for Fan / Fan Status (read only).
pub const FAN__FAN_STATUS_READ_ONLY: u16 = 0x027B;
/// Parameter opcode for Fan / Fan Control.
pub const FAN__FAN_CONTROL: u16 = 0x027D;
/// Parameter opcode for Picture / Adaptive Contrast.
pub const PICTURE__ADAPTIVE_CONTRAST: u16 = 0x028D;
/// Parameter opcode for Standby Mode.
pub const STANDBY_MODE: u16 = 0x029A;
/// Parameter opcode for SCART Mode.
pub const SCART_MODE: u16 = 0x029E;
/// Parameter opcode for `SpectraView` Engine / Luminance set.
pub const SPECTRAVIEW_ENGINE__LUMINANCE_SET: u16 = 0x02B3;
/// Parameter opcode for Current Luminance (read only).
pub const CURRENT_LUMINANCE_READ_ONLY: u16 = 0x02B4;
/// Parameter opcode for Bright Sensor Read (read only).
pub const BRIGHT_SENSOR_READ_READ_ONLY: u16 = 0x02B5;
/// Parameter opcode for OSD / OSD Transparency.
pub const OSD__OSD_TRANSPARENCY: u16 = 0x02B8;
/// Parameter opcode for Power LED Indicator.
pub const POWER_LED_INDICATOR: u16 = 0x02BE;
/// Parameter opcode for Test Pattern / VT Mode.
pub const TEST_PATTERN__VT_MODE: u16 = 0x02C3;
/// Parameter opcode for CSC Gain.
pub const CSC_GAIN: u16 = 0x02CA;
/// Parameter opcode for Reset / Menu Tree Reset.
pub const RESET__MENU_TREE_RESET: u16 = 0x02CB;
/// Parameter opcode for Adjust / Aspect / Zoom H Position.
pub const ADJUST__ASPECT__ZOOM_H_POSITION: u16 = 0x02CC;
/// Parameter opcode for Adjust / Aspect / Zoom V Position.
pub const ADJUST__ASPECT__ZOOM_V_POSITION: u16 = 0x02CD;
/// Parameter opcode for Adjust / Aspect / Base Zoom.
pub const ADJUST__ASPECT__BASE_ZOOM: u16 = 0x02CE;
/// Parameter opcode for DVI Mode.
pub const DVI_MODE: u16 = 0x02CF;
/// Parameter opcode for Tile Matrix / Tile Matrix # H Monitors.
pub const TILE_MATRIX__TILE_MATRIX_H_MONITORS: u16 = 0x02D0;
/// Parameter opcode for Tile Matrix / Tile Matrix # V Monitors.
pub const TILE_MATRIX__TILE_MATRIX_V_MONITORS: u16 = 0x02D1;
/// Parameter opcode for Tile Matrix / Tile Matrix Position.
pub const TILE_MATRIX__TILE_MATRIX_POSITION: u16 = 0x02D2;
/// Parameter opcode for Tile Matrix / Tile Matrix Mode.
pub const TILE_MATRIX__TILE_MATRIX_MODE: u16 = 0x02D3;
/// Parameter opcode for Tile Matrix / Tile Matrix Tile Comp.
pub const TILE_MATRIX__TILE_MATRIX_TILE_COMP: u16 = 0x02D5;
/// Parameter opcode for Video (AV Input) Power Save.
pub const VIDEO_AV_INPUT_POWER_SAVE: u16 = 0x02D6;
/// Parameter opcode for Image Flip.
pub const IMAGE_FLIP: u16 = 0x02D7;
/// Parameter opcode for Power On Delay.
pub const POWER_ON_DELAY: u16 = 0x02D8;
/// Parameter opcode for Adjust / Input Resolution.
pub const ADJUST__INPUT_RESOLUTION: u16 = 0x02DA;
/// Parameter opcode for Screen Saver / Screen Saver Gamma.
pub const SCREEN_SAVER__SCREEN_SAVER_GAMMA: u16 = 0x02DB;
/// Parameter opcode for Screen Saver / Screen Saver Brightness.
pub const SCREEN_SAVER__SCREEN_SAVER_BRIGHTNESS: u16 = 0x02DC;
/// Parameter opcode for Screen Saver / Screen Saver Motion.
pub const SCREEN_SAVER__SCREEN_SAVER_MOTION: u16 = 0x02DD;
/// Parameter opcode for Side Border Color.
pub const SIDE_BORDER_COLOR: u16 = 0x02DF;
/// Parameter opcode for Long Cable / Manual Sync Terminate.
pub const LONG_CABLE__MANUAL_SYNC_TERMINATE: u16 = 0x02E1;
/// Parameter opcode for Scan Mode.
pub const SCAN_MODE_ALT: u16 = 0x02E3;
/// Parameter opcode for Reset / Advanced Option Reset.
pub const RESET__ADVANCED_OPTION_RESET: u16 = 0x02E4;
/// Parameter opcode for Enable Schedule (set only).
pub const ENABLE_SCHEDULE: u16 = 0x02E5;
/// Parameter opcode for Disable Schedule (set only).
pub const DISABLE_SCHEDULE: u16 = 0x02E6;
/// Parameter opcode for `SpectraView` Engine / Custom Gamma Value.
pub const SPECTRAVIEW_ENGINE__CUSTOM_GAMMA_VALUE: u16 = 0x02E8;
/// Parameter opcode for OSD / Signal Information.
pub const SIGNAL_INFORMATION: u16 = 0x02EA;
/// Parameter opcode for Uniformity Correction Level.
pub const UNIFORMITY_CORRECTION_LEVEL: u16 = 0x02EE;
/// Parameter opcode for Long Cable / Comp DVI.
pub const LONG_CABLE__COMP_DVI: u16 = 0x02F0;
/// Parameter opcode for Reset / Gamma Programmable Reset.
pub const RESET__GAMMA_PROGRAMMABLE_RESET: u16 = 0x02F8;
/// Parameter opcode for Gamma Programmable LUT Size.
pub const GAMMA_PROGRAMMABLE_LUT_SIZE: u16 = 0x02F9;
/// Parameter opcode for ISF.
pub const ISF: u16 = 0x1000;
/// Parameter opcode for ISF Mode.
pub const ISF_MODE: u16 = 0x1001;
/// Parameter opcode for ISF Data Copy.
pub const ISF_DATA_COPY: u16 = 0x1002;
/// Parameter opcode for PIP / Text Ticker Mode.
pub const PIP__TEXT_TICKER_MODE: u16 = 0x1008;
/// Parameter opcode for PIP / Text Ticker Position.
pub const PIP__TEXT_TICKER_POSITION: u16 = 0x1009;
/// Parameter opcode for PIP / Text Ticker Size.
pub const PIP__TEXT_TICKER_SIZE: u16 = 0x100A;
/// Parameter opcode for PIP / Text Ticker Blend.
pub const PIP__TEXT_TICKER_BLEND: u16 = 0x100B;
/// Parameter opcode for PIP / Text Ticker Detect.
pub const PIP__TEXT_TICKER_DETECT: u16 = 0x100C;
/// Parameter opcode for PIP / Text Ticker Fade In.
pub const PIP__TEXT_TICKER_FADE_IN: u16 = 0x100D;
/// Parameter opcode for Carbon Footprint (g) (read only).
pub const CARBON_FOOTPRINT_G_READ_ONLY: u16 = 0x1010;
/// Parameter opcode for Carbon Footprint (kg) (read only).
pub const CARBON_FOOTPRINT_KG_READ_ONLY: u16 = 0x1011;
/// Parameter opcode for Carbon Usage (g) (read only).
pub const CARBON_USAGE_G_READ_ONLY: u16 = 0x1026;
/// Parameter opcode for Carbon Usage (kg) (read only).
pub const CARBON_USAGE_KG_READ_ONLY: u16 = 0x1027;
/// Parameter opcode for Carbon Footprint Savings No Reset (g) (read only).
pub const CARBON_FOOTPRINT_SAVINGS_NO_RESET_G_READ_ONLY: u16 = 0x1028;
/// Parameter opcode for Carbon Footprint Savings No Reset (kg) (read only).
pub const CARBON_FOOTPRINT_SAVINGS_NO_RESET_KG_READ_ONLY: u16 = 0x1029;
/// Parameter opcode for Carbon Usage No Reset (g) (read only).
pub const CARBON_USAGE_NO_RESET_G_READ_ONLY: u16 = 0x102A;
/// Parameter opcode for Carbon Usage No Reset (kg) (read only).
pub const CARBON_USAGE_NO_RESET_KG_READ_ONLY: u16 = 0x102B;
/// Parameter opcode for Custom Detect Priority 1.
pub const CUSTOM_DETECT_PRIORITY_1: u16 = 0x102E;
/// Parameter opcode for Custom Detect Priority 2.
pub const CUSTOM_DETECT_PRIORITY_2: u16 = 0x102F;
/// Parameter opcode for Custom Detect Priority 3.
pub const CUSTOM_DETECT_PRIORITY_3: u16 = 0x1030;
/// Parameter opcode for Custom Detect Priority 4.
pub const CUSTOM_DETECT_PRIORITY_4: u16 = 0x1031;
/// Parameter opcode for Custom Detect Priority 5.
pub const CUSTOM_DETECT_PRIORITY_5: u16 = 0x1032;
/// Parameter opcode for Ambient Brightness Low.
pub const AMBIENT_BRIGHTNESS_LOW: u16 = 0x1033;
/// Parameter opcode for Ambient Brightness High.
pub const AMBIENT_BRIGHTNESS_HIGH: u16 = 0x1034;
/// Parameter opcode for Screen Saver / Screen Saver Zoom.
pub const SCREEN_SAVER__SCREEN_SAVER_ZOOM: u16 = 0x1035;
/// Parameter opcode for Long Cable / Comp Manual Pole.
pub const LONG_CABLE__COMP_MANUAL_POLE: u16 = 0x1036;
/// Parameter opcode for Long Cable / Comp Manual Peak.
pub const LONG_CABLE__COMP_MANUAL_PEAK: u16 = 0x1037;
/// Parameter opcode for Long Cable / Comp Manual Gain.
pub const LONG_CABLE__COMP_MANUAL_GAIN: u16 = 0x1038;
/// Parameter opcode for Long Cable / Comp Manual Offset.
pub const LONG_CABLE__COMP_MANUAL_OFFSET: u16 = 0x1039;
/// Parameter opcode for Test Pattern / Test Pattern Red Level.
pub const TEST_PATTERN__TEST_PATTERN_RED_LEVEL: u16 = 0x103A;
/// Parameter opcode for Test Pattern / Test Pattern Green Level.
pub const TEST_PATTERN__TEST_PATTERN_GREEN_LEVEL: u16 = 0x103B;
/// Parameter opcode for Test Pattern / Test Pattern Blue Level.
pub const TEST_PATTERN__TEST_PATTERN_BLUE_LEVEL: u16 = 0x103C;
/// Parameter opcode for Long Cable / Comp Manual Equalize.
pub const LONG_CABLE__COMP_MANUAL_EQUALIZE: u16 = 0x103D;
/// Parameter opcode for External Control / External Control.
pub const EXTERNAL_CONTROL__EXTERNAL_CONTROL: u16 = 0x103E;
/// Parameter opcode for Fan / Fan Speed.
pub const FAN__FAN_SPEED: u16 = 0x103F;
/// Parameter opcode for HDMI Signal.
pub const HDMI_SIGNAL: u16 = 0x1040;
/// Parameter opcode for OPS / Option Slot Power.
pub const OPS__OPTION_SLOT_POWER: u16 = 0x1041;
/// Parameter opcode for EDID Switch.
pub const EDID_SWITCH: u16 = 0x1049;
/// Parameter opcode for Tile Matrix / Tile Matrix Memory.
pub const TILE_MATRIX__TILE_MATRIX_MEMORY: u16 = 0x104A;
/// Parameter opcode for `SpectraView` Engine / Picture Mode.
pub const SPECTRAVIEW_ENGINE__PICTURE_MODE: u16 = 0x1050;
/// Parameter opcode for `SpectraView` Engine / Preset.
pub const SPECTRAVIEW_ENGINE__PRESET: u16 = 0x1051;
/// Parameter opcode for `SpectraView` Engine / Target White Point CIE x (x1000).
pub const SPECTRAVIEW_ENGINE__TARGET_WHITE_POINT_CIE_X_X1000: u16 = 0x1052;
/// Parameter opcode for `SpectraView` Engine / Target White Point CIE y (x1000).
pub const SPECTRAVIEW_ENGINE__TARGET_WHITE_POINT_CIE_Y_X1000: u16 = 0x1053;
/// Parameter opcode for `SpectraView` Engine / Black Level (x10).
pub const SPECTRAVIEW_ENGINE__BLACK_LEVEL_X10: u16 = 0x1054;
/// Parameter opcode for `SpectraView` Engine / Target Colorspace Red CIE x (x1000).
pub const SPECTRAVIEW_ENGINE__TARGET_COLORSPACE_RED_CIE_X_X1000: u16 = 0x1055;
/// Parameter opcode for `SpectraView` Engine / Target Colorspace Red CIE y (x1000).
pub const SPECTRAVIEW_ENGINE__TARGET_COLORSPACE_RED_CIE_Y_X1000: u16 = 0x1056;
/// Parameter opcode for `SpectraView` Engine / Target Colorspace Green CIE x (x1000).
pub const SPECTRAVIEW_ENGINE__TARGET_COLORSPACE_GREEN_CIE_X_X1000: u16 = 0x1057;
/// Parameter opcode for `SpectraView` Engine / Target Colorspace Green CIE y (x1000).
pub const SPECTRAVIEW_ENGINE__TARGET_COLORSPACE_GREEN_CIE_Y_X1000: u16 = 0x1058;
/// Parameter opcode for `SpectraView` Engine / Target Colorspace Blue CIE x (x1000).
pub const SPECTRAVIEW_ENGINE__TARGET_COLORSPACE_BLUE_CIE_X_X1000: u16 = 0x1059;
/// Parameter opcode for `SpectraView` Engine / Target Colorspace Blue CIE y (x1000).
pub const SPECTRAVIEW_ENGINE__TARGET_COLORSPACE_BLUE_CIE_Y_X1000: u16 = 0x105A;
/// Parameter opcode for `SpectraView` Engine / Color Vision Emulation.
pub const SPECTRAVIEW_ENGINE__COLOR_VISION_EMULATION: u16 = 0x105B;
/// Parameter opcode for `SpectraView` Engine / Metamerism.
pub const SPECTRAVIEW_ENGINE__METAMERISM: u16 = 0x105C;
/// Parameter opcode for `SpectraView` Engine / Print Preview (3D LUT).
pub const SPECTRAVIEW_ENGINE__PRINT_PREVIEW_3D_LUT: u16 = 0x1069;
/// Parameter opcode for `SpectraView` Engine / 3D LUT/Prog Gamma Select.
pub const SPECTRAVIEW_ENGINE__3D_LUTPROG_GAMMA_SELECT: u16 = 0x106B;
/// Parameter opcode for `SpectraView` Engine / Reset Picture Mode.
pub const SPECTRAVIEW_ENGINE__RESET_PICTURE_MODE: u16 = 0x1070;
/// Parameter opcode for `SpectraView` Engine / Target Colorspace Reset.
pub const SPECTRAVIEW_ENGINE__TARGET_COLORSPACE_RESET: u16 = 0x1071;
/// Parameter opcode for Human Sensing / Human Sensing Mode.
pub const HUMAN_SENSING__HUMAN_SENSING_MODE: u16 = 0x1075;
/// Parameter opcode for Human Sensing / Human Sensing Reading.
pub const HUMAN_SENSING__HUMAN_SENSING_READING: u16 = 0x1076;
/// Parameter opcode for Human Sensing / Human Sensing Threshold.
pub const HUMAN_SENSING__HUMAN_SENSING_THRESHOLD: u16 = 0x1077;
/// Parameter opcode for Human Sensing / Human Sensing Start Time.
pub const HUMAN_SENSING__HUMAN_SENSING_START_TIME: u16 = 0x1078;
/// Parameter opcode for BNC Mode.
pub const BNC_MODE: u16 = 0x107E;
/// Parameter opcode for Group ID.
pub const GROUP_ID: u16 = 0x107F;
/// Parameter opcode for Audio / PIP Audio.
pub const AUDIO__PIP_AUDIO: u16 = 0x1080;
/// Parameter opcode for Audio / Audio Line Out.
pub const AUDIO__AUDIO_LINE_OUT: u16 = 0x1081;
/// Parameter opcode for PIP / Keep PIP Mode.
pub const PIP__KEEP_PIP_MODE: u16 = 0x1082;
/// Parameter opcode for PIP / PIP Aspect.
pub const PIP__PIP_ASPECT: u16 = 0x1083;
/// Parameter opcode for Closed Caption.
pub const CLOSED_CAPTION: u16 = 0x1084;
/// Parameter opcode for External Control / ID All Reply.
pub const EXTERNAL_CONTROL__ID_ALL_REPLY: u16 = 0x1085;
/// Parameter opcode for Input Change.
pub const INPUT_CHANGE: u16 = 0x1086;
/// Parameter opcode for Motion Compensation (120Hz).
pub const MOTION_COMPENSATION_120HZ: u16 = 0x1087;
/// Parameter opcode for Edge Compensation (Mura).
pub const EDGE_COMPENSATION__MURA: u16 = 0x1088;
/// Parameter opcode for OSD / OSD Off.
pub const OSD__OSD_OFF: u16 = 0x1089;
/// Parameter opcode for Shutdown.
pub const SHUTDOWN: u16 = 0x108A;
/// Parameter opcode for Option LAN Alert.
pub const OPTION_LAN_ALERT: u16 = 0x108B;
/// Parameter opcode for Edge Comp Type.
pub const EDGE_COMP_TYPE: u16 = 0x108C;
/// Parameter opcode for Edge Comp Brightness.
pub const EDGE_COMP_BRIGHTNESS: u16 = 0x108D;
/// Parameter opcode for D-SUB Mode.
pub const DSUB_MODE: u16 = 0x108E;
/// Parameter opcode for OSD / Display ID on OSD.
pub const OSD__DISPLAY_ID_ON_OSD: u16 = 0x1095;
/// Parameter opcode for Expert Analog Video / ADC Offset Base Red.
pub const EXPERT_ANALOG_VIDEO__ADC_OFFSET_BASE_RED: u16 = 0x1098;
/// Parameter opcode for Expert Analog Video / ADC Offset Base Green.
pub const EXPERT_ANALOG_VIDEO__ADC_OFFSET_BASE_GREEN: u16 = 0x1099;
/// Parameter opcode for Expert Analog Video / ADC Offset Base Blue.
pub const EXPERT_ANALOG_VIDEO__ADC_OFFSET_BASE_BLUE: u16 = 0x109A;
/// Parameter opcode for Expert Analog Video / ADC Offset Red.
pub const EXPERT_ANALOG_VIDEO__ADC_OFFSET_RED: u16 = 0x109B;
/// Parameter opcode for Expert Analog Video / ADC Offset Green.
pub const EXPERT_ANALOG_VIDEO__ADC_OFFSET_GREEN: u16 = 0x109C;
/// Parameter opcode for Expert Analog Video / ADC Offset Blue.
pub const EXPERT_ANALOG_VIDEO__ADC_OFFSET_BLUE: u16 = 0x109D;
/// Parameter opcode for Expert Analog Video / ADC Gain Red.
pub const EXPERT_ANALOG_VIDEO__ADC_GAIN_RED: u16 = 0x109E;
/// Parameter opcode for Expert Analog Video / ADC Gain Green.
pub const EXPERT_ANALOG_VIDEO__ADC_GAIN_GREEN: u16 = 0x109F;
/// Parameter opcode for Expert Analog Video / ADC Gain Blue.
pub const EXPERT_ANALOG_VIDEO__ADC_GAIN_BLUE: u16 = 0x10A0;
/// Parameter opcode for Digital Closed Caption.
pub const DIGITAL_CLOSED_CAPTION: u16 = 0x10A1;
/// Parameter opcode for Audio / Audio Volume Step.
pub const AUDIO__AUDIO_VOLUME_STEP: u16 = 0x10AD;
/// Parameter opcode for Audio / Option Slot Audio.
pub const AUDIO__OPTION_SLOT_AUDIO: u16 = 0x10B0;
/// Parameter opcode for PIP / PBP Type.
pub const PIP__PBP_TYPE: u16 = 0x10B5;
/// Parameter opcode for Screen Mute.
pub const SCREEN_MUTE: u16 = 0x10B6;
/// Parameter opcode for Auto Adjust.
pub const AUTO_ADJUST: u16 = 0x10B7;
/// Parameter opcode for OSD / OSD Flip.
pub const OSD__OSD_FLIP: u16 = 0x10B8;
/// Parameter opcode for PIP / PIP Size (Variable).
pub const PIP__PIP_SIZE__VARIABLE: u16 = 0x10B9;
/// Parameter opcode for Memo Display.
pub const MEMO_DISPLAY: u16 = 0x10BA;
/// Parameter opcode for Power On Delay - Link to ID.
pub const POWER_ON_DELAY_LINK_TO_ID: u16 = 0x10BC;
/// Parameter opcode for DDCI.
pub const DDCI: u16 = 0x10BE;
/// Parameter opcode for OPS / Internal PC Off Warning.
pub const OPS__INTERNAL_PC_OFF_WARNING: u16 = 0x10C0;
/// Parameter opcode for OPS / Internal PC Auto Off.
pub const OPS__INTERNAL_PC_AUTO_OFF: u16 = 0x10C1;
/// Parameter opcode for OPS / Internal PC Start.
pub const OPS__INTERNAL_PC_START: u16 = 0x10C2;
/// Parameter opcode for OPS / Internal PC Force Quit.
pub const OPS__INTERNAL_PC_FORCE_QUIT: u16 = 0x10C3;
/// Parameter opcode for Touch Panel Power Supply.
pub const TOUCH_PANEL_POWER_SUPPLY: u16 = 0x10C4;
/// Parameter opcode for Touch Panel PC Source.
pub const TOUCH_PANEL_PC_SOURCE: u16 = 0x10C5;
/// Parameter opcode for Human Sensing / Human Sensing Backlight.
pub const HUMAN_SENSING__HUMAN_SENSING_BACKLIGHT: u16 = 0x10C6;
/// Parameter opcode for Human Sensing / Human Sensing Volume.
pub const HUMAN_SENSING__HUMAN_SENSING_VOLUME: u16 = 0x10C7;
/// Parameter opcode for Room Light Sensing.
pub const ROOM_LIGHT_SENSING: u16 = 0x10C8;
/// Parameter opcode for Room Ambient Brightness Max.
pub const ROOM_AMBIENT_BRIGHTNESS_MAX: u16 = 0x10C9;
/// Parameter opcode for Input Change Super Input 1.
pub const INPUT_CHANGE_SUPER_INPUT_1: u16 = 0x10CE;
/// Parameter opcode for Input Change Super Input 2.
pub const INPUT_CHANGE_SUPER_INPUT_2: u16 = 0x10CF;
/// Parameter opcode for Human Sensing / Human Sensing Input.
pub const HUMAN_SENSING__HUMAN_SENSING_INPUT: u16 = 0x10D0;
/// Parameter opcode for Power Save Timer.
pub const POWER_SAVE_TIMER: u16 = 0x10D2;
/// Parameter opcode for LAN Power.
pub const LAN_POWER: u16 = 0x10D3;
/// Parameter opcode for IR Lock / IR Lock Settings Mode Select.
pub const IR_LOCK_SETTINGS_MODE_SELECT: u16 = 0x10D4;
/// Parameter opcode for IR Lock / IR Lock Settings Power.
pub const IR_LOCK_SETTINGS_POWER: u16 = 0x10D5;
/// Parameter opcode for IR Lock / IR Lock Settings Volume.
pub const IR_LOCK_SETTINGS_VOLUME: u16 = 0x10D6;
/// Parameter opcode for IR Lock / IR Lock Settings Min Volume.
pub const IR_LOCK_SETTINGS_MIN_VOLUME: u16 = 0x10D7;
/// Parameter opcode for IR Lock / IR Lock Settings Max Volume.
pub const IR_LOCK_SETTINGS_MAX_VOLUME: u16 = 0x10D8;
/// Parameter opcode for IR Lock / IR Lock Settings Input.
pub const IR_LOCK_SETTINGS_INPUT: u16 = 0x10D9;
/// Parameter opcode for IR Lock / IR Lock Settings Unlock Select 1.
pub const IR_LOCK_SETTINGS_UNLOCK_SELECT_1: u16 = 0x10DA;
/// Parameter opcode for IR Lock / IR Lock Settings Unlock Select 2.
pub const IR_LOCK_SETTINGS_UNLOCK_SELECT_2: u16 = 0x10DB;
/// Parameter opcode for IR Lock / IR Lock Settings Unlock Select 3.
pub const IR_LOCK_SETTINGS_UNLOCK_SELECT_3: u16 = 0x10DC;
/// Parameter opcode for Human Sensing / Human Sensing Backlight On/Off.
pub const HUMAN_SENSING__HUMAN_SENSING_BACKLIGHT_ONOFF: u16 = 0x10DD;
/// Parameter opcode for Human Sensing / Human Sensing Volume On/Off.
pub const HUMAN_SENSING__HUMAN_SENSING_VOLUME_ONOFF: u16 = 0x10DE;
/// Parameter opcode for Human Sensing / Human Sensing Input On/Off.
pub const HUMAN_SENSING__HUMAN_SENSING_INPUT_ONOFF: u16 = 0x10DF;
/// Parameter opcode for Fan / Fan Control Sensor 1 Set Temperature.
pub const FAN__FAN_CONTROL_SENSOR_1_SET_TEMPERATURE: u16 = 0x10E0;
/// Parameter opcode for Fan / Fan Control Sensor 1 Temperature from max.
pub const FAN__FAN_CONTROL_SENSOR_1_TEMPERATURE_FROM_MAX: u16 = 0x10E1;
/// Parameter opcode for Fan / Fan Control Sensor 2 Set Temperature.
pub const FAN__FAN_CONTROL_SENSOR_2_SET_TEMPERATURE: u16 = 0x10E2;
/// Parameter opcode for Fan / Fan Control Sensor 2 Temperature from max.
pub const FAN__FAN_CONTROL_SENSOR_2_TEMPERATURE_FROM_MAX: u16 = 0x10E3;
/// Parameter opcode for Fan / Fan Control Sensor 3 Set Temperature.
pub const FAN__FAN_CONTROL_SENSOR_3_SET_TEMPERATURE: u16 = 0x10E4;
/// Parameter opcode for Fan / Fan Control Sensor 3 Temperature from max.
pub const FAN__FAN_CONTROL_SENSOR_3_TEMPERATURE_FROM_MAX: u16 = 0x10E5;
/// Parameter opcode for Video Loop Out Setting.
pub const VIDEO_LOOP_OUT_SETTING: u16 = 0x10EA;
/// Parameter opcode for Intelligent Wireless Data.
pub const INTELLIGENT_WIRELESS_DATA: u16 = 0x10EC;
/// Parameter opcode for RF-Tag Destination ID (read only).
pub const RF_TAG_DESTINATION_ID_READ_ONLY: u16 = 0x10EE;
/// Parameter opcode for Bowling Mode.
pub const BOWLING_MODE: u16 = 0x10EF;
/// Parameter opcode for Human Sensing / Human Sensor attachment status (read only).
pub const HUMAN_SENSING__HUMAN_SENSOR_ATTACHMENT_STATUS_READ_ONLY: u16 = 0x10F0;
/// Parameter opcode for `DisplayPort` Terminal Select.
pub const DISPLAYPORT_TERMINAL_SELECT: u16 = 0x10F1;
/// Parameter opcode for `DisplayPort` Terminal Type.
pub const DISPLAYPORT_TERMINAL_TYPE: u16 = 0x10F2;
/// Parameter opcode for Extended Power Save.
pub const EXTENDED_POWER_SAVE: u16 = 0x10F5;
/// Parameter opcode for Auto Power Save Time (sec x5).
pub const AUTO_POWER_SAVE_TIME_SEC_X5: u16 = 0x10F6;
/// Parameter opcode for Auto Standby Time (sec x5).
pub const AUTO_STANDBY_TIME_SEC_X5: u16 = 0x10F7;
/// Parameter opcode for Tile Matrix / Frame Comp Mode.
pub const TILE_MATRIX__FRAME_COMP_MODE: u16 = 0x1101;
/// Parameter opcode for Tile Matrix / Frame Comp Auto Value.
pub const TILE_MATRIX__FRAME_COMP_AUTO_VALUE: u16 = 0x1102;
/// Parameter opcode for Tile Matrix / Frame Comp Manual Value.
pub const TILE_MATRIX__FRAME_COMP_MANUAL_VALUE: u16 = 0x1103;
/// Parameter opcode for Tile Matrix / V Scan Reverse Mode.
pub const TILE_MATRIX__V_SCAN_REVERSE_MODE: u16 = 0x1104;
/// Parameter opcode for Tile Matrix / V Scan Reverse Manual.
pub const TILE_MATRIX__V_SCAN_REVERSE_MANUAL: u16 = 0x1105;
/// Parameter opcode for Input (Alt).
pub const INPUT_ALT: u16 = 0x1106;
/// Parameter opcode for UHD Upscaling.
pub const UHD_UPSCALING: u16 = 0x1109;
/// Parameter opcode for PIP / Active Window.
pub const PIP__ACTIVE_WINDOW: u16 = 0x110B;
/// Parameter opcode for PIP / Active Frame.
pub const PIP__ACTIVE_FRAME: u16 = 0x110D;
/// Parameter opcode for PIP / Input Select Window 1.
pub const PIP__INPUT_SELECT_WINDOW_1: u16 = 0x110E;
/// Parameter opcode for PIP / Input Select Window 2.
pub const PIP__INPUT_SELECT_WINDOW_2: u16 = 0x110F;
/// Parameter opcode for PIP / Input Select Window 3.
pub const PIP__INPUT_SELECT_WINDOW_3: u16 = 0x1110;
/// Parameter opcode for PIP / Input Select Window 4.
pub const PIP__INPUT_SELECT_WINDOW_4: u16 = 0x1111;
/// Parameter opcode for PIP / Pivot Window 1.
pub const PIP__PIVOT_WINDOW_1: u16 = 0x1112;
/// Parameter opcode for PIP / Pivot Window 2.
pub const PIP__PIVOT_WINDOW_2: u16 = 0x1113;
/// Parameter opcode for PIP / Pivot Window 3.
pub const PIP__PIVOT_WINDOW_3: u16 = 0x1114;
/// Parameter opcode for PIP / Pivot Window 4.
pub const PIP__PIVOT_WINDOW_4: u16 = 0x1115;
/// Parameter opcode for PIP / Pivot All Windows.
pub const PIP__PIVOT_ALL_WINDOWS: u16 = 0x1116;
/// Parameter opcode for OSD / Communications Information.
pub const OSD__COMMUNICATIONS_INFORMATION: u16 = 0x1117;
/// Parameter opcode for HDMI/DVI Select.
pub const HDMIDVI_SELECT: u16 = 0x1118;
/// Parameter opcode for `DisplayPort` Bit Rate.
pub const DISPLAY_PORT_BIT_RATE: u16 = 0x1119;
/// Parameter opcode for Long Cable / Comp DVI2.
pub const LONG_CABLE__COMP_DVI2: u16 = 0x111A;
/// Parameter opcode for Long Cable / Comp HDMI1.
pub const LONG_CABLE__COMP_HDMI1: u16 = 0x111B;
/// Parameter opcode for Long Cable / Comp HDMI2.
pub const LONG_CABLE__COMP_HDMI2: u16 = 0x111C;
/// Parameter opcode for Long Cable / Comp HDMI3.
pub const LONG_CABLE__COMP_HDMI3: u16 = 0x111D;
/// Parameter opcode for Long Cable / Comp HDMI4.
pub const LONG_CABLE__COMP_HDMI4: u16 = 0x111E;
/// Parameter opcode for Input Configuration / Preset 1 Mode.
pub const INPUT_CONFIGURATION__PRESET_1_MODE: u16 = 0x111F;
/// Parameter opcode for Input Configuration / Preset 2 Mode.
pub const INPUT_CONFIGURATION__PRESET_2_MODE: u16 = 0x1120;
/// Parameter opcode for Input Configuration / Preset 3 Mode.
pub const INPUT_CONFIGURATION__PRESET_3_MODE: u16 = 0x1121;
/// Parameter opcode for Input Configuration / Top Left.
pub const INPUT_CONFIGURATION__TOP_LEFT: u16 = 0x1122;
/// Parameter opcode for Input Configuration / Top Right.
pub const INPUT_CONFIGURATION__TOP_RIGHT: u16 = 0x1123;
/// Parameter opcode for Input Configuration / Bottom Left.
pub const INPUT_CONFIGURATION__BOTTOM_LEFT: u16 = 0x1124;
/// Parameter opcode for Input Configuration / Bottom Right.
pub const INPUT_CONFIGURATION__BOTTOM_RIGHT: u16 = 0x1125;
/// Parameter opcode for Input Configuration / Left.
pub const INPUT_CONFIGURATION__LEFT: u16 = 0x1126;
/// Parameter opcode for Input Configuration / Right.
pub const INPUT_CONFIGURATION__RIGHT: u16 = 0x1127;
/// Parameter opcode for Input Configuration / Top.
pub const INPUT_CONFIGURATION__TOP: u16 = 0x1128;
/// Parameter opcode for Input Configuration / Bottom.
pub const INPUT_CONFIGURATION__BOTTOM: u16 = 0x1129;
/// Parameter opcode for Text Ticker / Window 1.
pub const TEXT_TICKER__WINDOW_1: u16 = 0x112A;
/// Parameter opcode for Text Ticker / Window 2.
pub const TEXT_TICKER__WINDOW_2: u16 = 0x112B;
/// Parameter opcode for Adjust / Aspect / Extension Zoom.
pub const ADJUST__ASPECT__EXTENSION_ZOOM: u16 = 0x112C;
/// Parameter opcode for Adjust / Aspect / Extension H Zoom.
pub const ADJUST__ASPECT__EXTENSION_H_ZOOM: u16 = 0x112D;
/// Parameter opcode for Adjust / Aspect / Extension V Zoom.
pub const ADJUST__ASPECT__EXTENSION_V_ZOOM: u16 = 0x112E;
/// Parameter opcode for `SpectraView` Engine / `SpectraView` Engine Mode.
pub const SPECTRAVIEW_ENGINE__SPECTRAVIEW_ENGINE_MODE: u16 = 0x1147;
/// Parameter opcode for Human Sensing / Human Sensor Status.
pub const HUMAN_SENSING_HUMAN_SENSOR_STATUS: u16 = 0x114C;
/// Parameter opcode for Command Transfer.
pub const COMMAND_TRANSFER: u16 = 0x114F;
/// Parameter opcode for OSD / Close/Mute OSD.
pub const OSD_CLOSE_OSD: u16 = 0x1157;
/// Parameter opcode for Multi Input / Terminal Settings / `DisplayPort`.
pub const MULTI_INPUT_TERMINAL_SETTINGS_DISPLAYPORT: u16 = 0x1167;
/// Parameter opcode for Multi Input / Terminal Settings / HDMI.
pub const MULTI_INPUT_TERMINAL_SETTINGS_HDMI: u16 = 0x1168;
/// Parameter opcode for Control / IR Lock Settings / Channel.
pub const CONTROL_IR_LOCK_SETTINGS_CHANNEL: u16 = 0x1169;
/// Parameter opcode for Control / Key Lock Settings / Mode Select.
pub const CONTROL_KEY_LOCK_SETTINGS_MODE_SELECT: u16 = 0x116A;
/// Parameter opcode for Control / Key Lock Settings / Power.
pub const CONTROL_KEY_LOCK_SETTINGS_POWER: u16 = 0x116B;
/// Parameter opcode for Control / Key Lock Settings / Volume.
pub const CONTROL_KEY_LOCK_SETTINGS_VOLUME: u16 = 0x116C;
/// Parameter opcode for Control / Key Lock Settings / Min Volume.
pub const CONTROL_KEY_LOCK_SETTINGS_MIN_VOLUME: u16 = 0x116D;
/// Parameter opcode for Control / Key Lock Settings / Max Volume.
pub const CONTROL_KEY_LOCK_SETTINGS_MAX_VOLUME: u16 = 0x116E;
/// Parameter opcode for Control / Key Lock Settings / Input.
pub const CONTROL_KEY_LOCK_SETTINGS_INPUT: u16 = 0x116F;
/// Parameter opcode for Control / Key Lock Settings / Channel.
pub const CONTROL_KEY_LOCK_SETTINGS_CHANNEL: u16 = 0x1170;
/// Parameter opcode for Control / Power Indicator / Schedule Indicator.
pub const CONTROL_POWER_INDICATOR_SCHEDULE_INDICATOR: u16 = 0x1171;
/// Parameter opcode for Control / USB / USB Touch Power.
pub const CONTROL_USB_USB_TOUCH_POWER: u16 = 0x1172;
/// Parameter opcode for Control / USB / USB External Control.
pub const CONTROL_USB_USB_EXTERNAL_CONTROL: u16 = 0x1173;
/// Parameter opcode for Control / USB / USB PC Source.
pub const CONTROL_USB_USB_PC_SOURCE: u16 = 0x1174;
/// Parameter opcode for Control / USB / USB Power.
pub const CONTROL_USB_USB_POWER: u16 = 0x1175;
/// Parameter opcode for Control / CEC.
pub const CONTROL_CEC: u16 = 0x1176;
/// Parameter opcode for Control / CEC Auto Turn Off.
pub const CONTROL_CEC_AUTO_TURN_OFF: u16 = 0x1177;
/// Parameter opcode for Control / CEC Audio Receiver.
pub const CONTROL_CEC_AUDIO_RECEIVER: u16 = 0x1178;
/// Parameter opcode for Control / CEC Search Device.
pub const CONTROL_CEC_SEARCH_DEVICE: u16 = 0x1179;
/// Parameter opcode for OSD / Key Guide.
pub const OSD_KEY_GUIDE: u16 = 0x117A;
/// Parameter opcode for Power Save Message.
pub const POWER_SAVE_MESSAGE: u16 = 0x117B;
/// Parameter opcode for Compute Module / Power Supply.
pub const COMPUTE_MODULE_POWER_SUPPLY: u16 = 0x117C;
/// Parameter opcode for Compute Module / Auto Power On.
pub const COMPUTE_MODULE_AUTO_POWER_ON: u16 = 0x117D;
/// Parameter opcode for Compute Module / USB Boot Mode.
pub const COMPUTE_MODULE_USB_BOOT_MODE: u16 = 0x117E;
/// Parameter opcode for Compute Module / IR Signal.
pub const COMPUTE_MODULE_IR_SIGNAL: u16 = 0x117F;
/// Parameter opcode for Compute Module / Monitor Control.
pub const COMPUTE_MODULE_MONITOR_CONTROL: u16 = 0x1180;
/// Parameter opcode for Compute Module / Shutdown Signal.
pub const COMPUTE_MODULE_SHUTDOWN_SIGNAL: u16 = 0x1181;
/// Parameter opcode for Compute Module / Power Supply Off Delay.
pub const COMPUTE_MODULE_POWER_SUPPLY_OFF_DELAY: u16 = 0x1182;
/// Parameter opcode for DP Power setting.
pub const DP_POWER_SETTING: u16 = 0x1183;
/// Parameter opcode for Dual Link HDCP SW.
pub const DUAL_LINK_HDCP_SWITCH: u16 = 0x1184;
/// Parameter opcode for Internal Touch.
pub const INTERNAL_TOUCH: u16 = 0x1185;
/// Parameter opcode for HDMI SW Through.
pub const HDMI_SW_THROUGH: u16 = 0x1186;
/// Parameter opcode for Compute Module / Watchdog Timer / Enable.
pub const COMPUTE_MODULE_WATCHDOG_TIMER_ENABLE: u16 = 0x119B;
/// Parameter opcode for Compute Module / Watchdog Timer / Start Up Time (sec x10).
pub const COMPUTE_MODULE_WATCHDOG_TIMER_START_UP_TIME: u16 = 0x119C;
/// Parameter opcode for Compute Module / Watchdog Timer / Period Time (sec x10).
pub const COMPUTE_MODULE_WATCHDOG_TIMER_PERIOD_TIME: u16 = 0x119D;
/// Parameter opcode for Compute Module / Watchdog Timer / Reset.
pub const COMPUTE_MODULE_WATCHDOG_TIMER_RESET: u16 = 0x119E;
/// Parameter opcode for Compute Module / Fan Power Mode.
pub const COMPUTE_MODULE_FAN_POWER_MODE: u16 = 0x11B5;
/// Parameter opcode for Compute Module / Fan Power Status (read only).
pub const COMPUTE_MODULE_FAN_POWER_STATUS: u16 = 0x11B6;
/// Parameter opcode for Compute Module / Auto Shutdown.
pub const COMPUTE_MODULE_AUTO_SHUTDOWN: u16 = 0x11B7;
/// Parameter opcode for Total Operating Time (upper) (minutes) (read only).
pub const TOTAL_OPERATING_TIME__UPPER___MINUTES___READ_ONLY: u16 = 0x11FA;
/// Parameter opcode for Total Operating Time (lower) (minutes) (read only).
pub const TOTAL_OPERATING_TIME__LOWER___MINUTES___READ_ONLY: u16 = 0x11FB;
/// Parameter opcode for Operating Time On (upper) (minutes) (read only).
pub const OPERATING_TIME_ON__UPPER___MINUTES___READ_ONLY: u16 = 0x11FE;
/// Parameter opcode for Operating Time On (lower) (minutes) (read only).
pub const OPERATING_TIME_ON__LOWER___MINUTES___READ_ONLY: u16 = 0x11FF;

/// IR remote key name to code (`PD_IR_COMMAND_CODES`), for [`crate::Monitor::send_ir_remote_control_code`].
pub const IR_COMMAND_CODES: &[(&str, u8)] = &[
    ("power", 0x03),
    ("standby", 0x4e),
    ("power_on", 0x52),
    ("menu", 0x20),
    ("display", 0x19),
    ("up", 0x15),
    ("-", 0x21),
    ("set", 0x23),
    ("+", 0x22),
    ("auto", 0x1c),
    ("down", 0x14),
    ("exit", 0x1f),
    ("1", 0x08),
    ("2", 0x09),
    ("3", 0x0a),
    ("4", 0x0b),
    ("5", 0x0c),
    ("6", 0x0d),
    ("7", 0x0e),
    ("8", 0x0f),
    ("9", 0x10),
    ("0", 0x12),
    ("hyphen", 0x44),
    ("ent", 0x45),
    ("vol+", 0x17),
    ("vol-", 0x16),
    ("ch+", 0x33),
    ("ch-", 0x32),
    ("guide", 0x34),
    ("mute", 0x1b),
    ("still", 0x27),
    ("capture", 0x28),
    ("dvi", 0x2d),
    ("displayport", 0x55),
    ("vga", 0x04),
    ("rgbhv", 0x2e),
    ("hdmi", 0x42),
    ("dvdhd", 0x31),
    ("ypbpr", 0x31),
    ("video", 0x06),
    ("svideo", 0x54),
    ("dvi1", 0x65),
    ("dvi2", 0x5b),
    ("hdmi1", 0x64),
    ("hdmi2", 0x58),
    ("hdmi3", 0x59),
    ("hdmi4", 0x5a),
    ("displayport1", 0x66),
    ("displayport2", 0x67),
    ("media_player", 0x68),
    ("compute_module", 0x69),
    ("picture_mode", 0x1d),
    ("aspect", 0x29),
    ("sound", 0x43),
    ("option", 0x39),
    ("image_flip", 0x57),
    ("option_menu", 0x56),
    ("audio_input", 0x1e),
    ("active_picture", 0x5f),
    ("multipicture_on_off", 0x24),
    ("multipicture_mode", 0x63),
    ("multipicture_change", 0x26),
    ("multipicture_picture_aspect", 0x62),
    ("multipicture_rotate", 0x60),
    ("multipicture_rotate_all", 0x61),
    ("preset1", 0x5c),
    ("preset2", 0x5d),
    ("preset3", 0x5e),
];

/// Self-diagnosis result codes (`DISPLAY_DIAGNOSTIC_ERROR_CODES`).
pub const DIAGNOSTIC_ERROR_CODES: &[(u8, &str)] = &[
    (0x00, "Normal"),
    (0x70, "Standby-power +3.3V abnormality"),
    (0x71, "Standby-power +5V abnormality"),
    (0x72, "Panel-power +12V abnormality"),
    (0x73, "Main-power +2.5V abnormality"),
    (0x74, "Main-power +1.8V abnormality"),
    (0x75, "Main-power +5V abnormality"),
    (0x76, "Sub-power +3.3V abnormality"),
    (0x77, "Main-power +3.3V abnormality"),
    (0x78, "Inverter power/Option slot2 power +24V Abnormality"),
    (0x80, "Cooling fan-1 abnormality"),
    (0x81, "Cooling fan-2 abnormality"),
    (0x82, "Cooling fan-3 abnormality)"),
    (0x83, "COMPUTE MODULE Cooling fan abnormality"),
    (0x90, "LED Backlight abnormality"),
    (0x91, "LED Backlight abnormality"),
    (0xA0, "Temperature abnormality -shutdown"),
    (0xA1, "Temperature abnormality - half brightness"),
    (
        0xA2,
        "SENSOR reached at the temperature that the user had specified.",
    ),
    (0xB0, "No signal"),
    (0xC0, "Option board (SLOT3) abnormality"),
    (0xD0, "PROOF OF PLAY buffer full"),
    (0xD1, "RTC error"),
    (0xE0, "System/EEPROM error"),
    (0xE1, "Pegasus error"),
    (0xE2, "LPM-Mission communication error"),
    (0xE3, "NFC-EEPROM error"),
    (0xE4, "CPLD error"),
];

/// Fan status values (`DISPLAY_FAN_STATUS`).
pub const FAN_STATUS: &[(u8, &str)] = &[(0x00, "Off"), (0x01, "On"), (0x02, "Error")];

/// Look up a value in one of the `(code, text)` tables above.
#[must_use]
pub fn lookup(table: &[(u8, &'static str)], code: u8) -> Option<&'static str> {
    table
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, text)| *text)
}

/// Code of an IR remote key by its SDK name (`"power"`, `"hdmi1"`, ...).
#[must_use]
pub fn ir_code(name: &str) -> Option<u8> {
    IR_COMMAND_CODES
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, code)| *code)
}
