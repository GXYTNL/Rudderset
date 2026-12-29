import React from "react";

interface IconProps {
  size?: number;
  className?: string;
}

const base = (size = 18) => ({
  width: size,
  height: size,
  viewBox: "0 0 24 24",
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 1.85,
  strokeLinecap: "round" as const,
  strokeLinejoin: "round" as const,
});

export const IconLogo: React.FC<IconProps> = ({ size = 20 }) => (
  <svg {...base(size)}>
    <circle cx="12" cy="12" r="3.2" />
    <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
  </svg>
);

export const IconSearch: React.FC<IconProps> = ({ size = 16 }) => (
  <svg {...base(size)}>
    <circle cx="11" cy="11" r="7" />
    <path d="m20 20-3.5-3.5" />
  </svg>
);

export const IconHome: React.FC<IconProps> = ({ size = 17 }) => (
  <svg {...base(size)}>
    <path d="m3 10.5 9-7 9 7V20a1 1 0 0 1-1 1h-5.5v-6.5h-5V21H4a1 1 0 0 1-1-1v-9.5Z" />
  </svg>
);

export const IconZap: React.FC<IconProps> = ({ size = 17 }) => (
  <svg {...base(size)}>
    <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" />
  </svg>
);

export const IconShield: React.FC<IconProps> = ({ size = 17 }) => (
  <svg {...base(size)}>
    <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z" />
  </svg>
);

export const IconHistory: React.FC<IconProps> = ({ size = 17 }) => (
  <svg {...base(size)}>
    <path d="M3 12a9 9 0 1 0 3-6.7L3 8" />
    <path d="M3 3v5h5" />
    <path d="M12 7v5l3 2" />
  </svg>
);

export const IconFileText: React.FC<IconProps> = ({ size = 17 }) => (
  <svg {...base(size)}>
    <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z" />
    <path d="M14 2v6h6" />
    <path d="M8 13h8M8 17h6" />
  </svg>
);

export const IconList: React.FC<IconProps> = ({ size = 17 }) => (
  <svg {...base(size)}>
    <path d="M8 6h13M8 12h13M8 18h13" />
    <path d="M3 6h.01M3 12h.01M3 18h.01" />
  </svg>
);

export const IconSun: React.FC<IconProps> = ({ size = 16 }) => (
  <svg {...base(size)}>
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41" />
  </svg>
);

export const IconMoon: React.FC<IconProps> = ({ size = 16 }) => (
  <svg {...base(size)}>
    <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79Z" />
  </svg>
);

export const IconExternal: React.FC<IconProps> = ({ size = 15 }) => (
  <svg {...base(size)}>
    <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
    <polyline points="15 3 21 3 21 9" />
    <line x1="10" y1="14" x2="21" y2="3" />
  </svg>
);

export const IconStar: React.FC<IconProps & { filled?: boolean }> = ({ size = 15, filled }) => (
  <svg {...base(size)} fill={filled ? "currentColor" : "none"}>
    <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
  </svg>
);

export const CategoryIcon: React.FC<{ id: string; size?: number }> = ({ id, size = 17 }) => {
  switch (id) {
    case "system":
      return <svg {...base(size)}><rect x="2" y="3" width="20" height="14" rx="2" /><path d="M8 21h8M12 17v4" /></svg>;
    case "bluetooth_and_devices":
      return <svg {...base(size)}><path d="m7 7 10 10-5 5V2l5 5L7 17" /></svg>;
    case "network_and_internet":
      return <svg {...base(size)}><circle cx="12" cy="12" r="10" /><path d="M2 12h20M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10Z" /></svg>;
    case "personalization":
      return <svg {...base(size)}><path d="M12 2a10 10 0 0 0 0 20c1.5 0 2.5-1 2.5-2.2 0-.6-.2-1.1-.6-1.5-.4-.4-.6-.9-.6-1.5 0-1.2 1-2.2 2.2-2.2H18a4 4 0 0 0 4-4c0-4.8-4.5-8.6-10-8.6Z" /><circle cx="7.5" cy="10.5" r="1" /><circle cx="11.5" cy="7.5" r="1" /><circle cx="15.5" cy="9.5" r="1" /></svg>;
    case "apps":
      return <svg {...base(size)}><rect x="3" y="3" width="7" height="7" rx="1.5" /><rect x="14" y="3" width="7" height="7" rx="1.5" /><rect x="3" y="14" width="7" height="7" rx="1.5" /><rect x="14" y="14" width="7" height="7" rx="1.5" /></svg>;
    case "accounts":
      return <svg {...base(size)}><circle cx="12" cy="8" r="4" /><path d="M4 20c0-3.8 3.6-6 8-6s8 2.2 8 6" /></svg>;
    case "time_and_language":
      return <svg {...base(size)}><circle cx="12" cy="12" r="9" /><path d="M12 7v5l3 3" /></svg>;
    case "gaming":
      return <svg {...base(size)}><rect x="2" y="6" width="20" height="12" rx="4" /><path d="M6 12h4M8 10v4M15 11h.01M18 13h.01" /></svg>;
    case "accessibility":
      return <svg {...base(size)}><circle cx="12" cy="5" r="2" /><path d="m5 9 7 2 7-2M12 11v10M9 21l3-6 3 6" /></svg>;
    case "privacy_and_security":
      return <IconShield size={size} />;
    case "windows_update":
      return <svg {...base(size)}><path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" /><path d="M3 3v5h5" /><path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" /><path d="M16 16h5v5" /></svg>;
    case "advanced_management":
      return <svg {...base(size)}><path d="M4 17l6-6-6-6M12 19h8" /></svg>;
    case "integration_center":
      return <IconZap size={size} />;
    default:
      return <IconLogo size={size} />;
  }
};

export const IconSettings: React.FC<IconProps> = ({ size = 16 }) => (
  <svg {...base(size)}>
    <circle cx="12" cy="12" r="3" />
    <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
  </svg>
);

export const IconGlobe: React.FC<IconProps> = ({ size = 16 }) => (
  <svg {...base(size)}>
    <circle cx="12" cy="12" r="10" />
    <path d="M2 12h20M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10Z" />
  </svg>
);

export const IconRefresh: React.FC<IconProps> = ({ size = 16 }) => (
  <svg {...base(size)}>
    <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
    <path d="M3 3v5h5" />
    <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" />
    <path d="M16 16h5v5" />
  </svg>
);

export const IconInfo: React.FC<IconProps> = ({ size = 16 }) => (
  <svg {...base(size)}>
    <circle cx="12" cy="12" r="10" />
    <path d="M12 16v-4" />
    <path d="M12 8h.01" />
  </svg>
);

export const IconPower: React.FC<IconProps> = ({ size = 16 }) => (
  <svg {...base(size)}>
    <path d="M12 2v10" />
    <path d="M18.4 6.6a9 9 0 1 1-12.77.04" />
  </svg>
);

export const IconTray: React.FC<IconProps> = ({ size = 16 }) => (
  <svg {...base(size)}>
    <rect x="3" y="4" width="18" height="14" rx="2" />
    <path d="M3 14h18" />
    <path d="M12 8v4m0 0-2-2m2 2 2-2" />
  </svg>
);

export const SubcategoryIcon: React.FC<{ id: string; size?: number }> = ({ id, size = 20 }) => {
  switch (id) {
    case "display":
      return <svg {...base(size)}><rect x="2" y="4" width="20" height="14" rx="2" /><path d="M8 21h8" /></svg>;
    case "sound":
      return <svg {...base(size)}><path d="M11 5 6 9H2v6h4l5 4V5z" /><path d="M15.5 8.5a5 5 0 0 1 0 7" /></svg>;
    case "notification":
      return <svg {...base(size)}><path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" /><path d="M13.7 21a2 2 0 0 1-3.4 0" /></svg>;
    case "focus":
      return <svg {...base(size)}><circle cx="12" cy="12" r="8" /><circle cx="12" cy="12" r="3" /></svg>;
    case "power":
      return <IconPower size={size} />;
    case "storage":
      return <svg {...base(size)}><ellipse cx="12" cy="6" rx="8" ry="3" /><path d="M4 6v6c0 1.7 3.6 3 8 3s8-1.3 8-3V6" /><path d="M4 12v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6" /></svg>;
    case "multitask":
      return <svg {...base(size)}><rect x="3" y="4" width="10" height="8" rx="1" /><rect x="11" y="12" width="10" height="8" rx="1" /></svg>;
    case "clipboard":
      return <svg {...base(size)}><rect x="8" y="3" width="8" height="4" rx="1" /><path d="M9 5H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-3" /></svg>;
    case "startup":
      return <IconTray size={size} />;
    case "about":
      return <IconInfo size={size} />;
    case "screenshot":
      return <svg {...base(size)}><path d="M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3" /><circle cx="12" cy="12" r="3" /></svg>;
    case "phone":
      return <svg {...base(size)}><rect x="7" y="2" width="10" height="20" rx="2" /><path d="M11 18h2" /></svg>;
    case "colors":
      return <svg {...base(size)}><circle cx="12" cy="12" r="9" /><path d="M12 3a9 9 0 0 1 0 18z" fill="currentColor" stroke="none" /></svg>;
    case "taskbar":
      return <svg {...base(size)}><rect x="2" y="4" width="20" height="16" rx="2" /><path d="M2 16h20M6 18h.01M10 18h.01" /></svg>;
    case "explorer":
      return <svg {...base(size)}><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /></svg>;
    case "effects":
      return <svg {...base(size)}><path d="m12 3 1.8 4.7L18.5 9.5l-4.7 1.8L12 16l-1.8-4.7L5.5 9.5l4.7-1.8z" /><path d="M18 16l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8z" /></svg>;
    case "background":
      return <svg {...base(size)}><rect x="3" y="4" width="18" height="16" rx="2" /><circle cx="8.5" cy="9" r="1.5" /><path d="m21 16-5-5-9 9" /></svg>;
    case "lockscreen":
      return <svg {...base(size)}><rect x="5" y="11" width="14" height="10" rx="2" /><path d="M8 11V7a4 4 0 0 1 8 0v4" /></svg>;
    case "theme":
      return <svg {...base(size)}><path d="M12 3a9 9 0 1 0 0 18c1.2 0 2-.9 2-2 0-.5-.2-1-.5-1.3-.3-.3-.5-.8-.5-1.2 0-1 0-2 2-2H17a4 4 0 0 0 4-4c0-4.2-4-7.5-9-7.5z" /><circle cx="7.5" cy="11" r=".8" /><circle cx="10" cy="7" r=".8" /><circle cx="14.5" cy="7" r=".8" /></svg>;
    case "desktopicons":
      return <svg {...base(size)}><rect x="3" y="3" width="6" height="6" rx="1" /><rect x="15" y="3" width="6" height="6" rx="1" /><rect x="3" y="15" width="6" height="6" rx="1" /><path d="M15 18h6" /></svg>;
    case "start":
      return <svg {...base(size)}><rect x="3" y="3" width="8" height="8" rx="1" /><rect x="13" y="3" width="8" height="8" rx="1" /><rect x="3" y="13" width="8" height="8" rx="1" /><rect x="13" y="13" width="8" height="8" rx="1" /></svg>;
    case "lighting":
      return <svg {...base(size)}><path d="M9 18h6M10 21h4" /><path d="M12 3a6 6 0 0 0-3.5 10.9c.6.5.9 1.2 1 2.1h5c.1-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z" /></svg>;
    case "fonts":
      return <svg {...base(size)}><path d="M5 19 11 5h2l6 14M7.5 14h9" /></svg>;
    case "deviceusage":
      return <svg {...base(size)}><rect x="3" y="4" width="18" height="12" rx="2" /><path d="M8 20h8M12 16v4" /><path d="m7 11 3-3 2 2 4-4" /></svg>;
    case "touchkeyboard":
      return <svg {...base(size)}><rect x="2" y="6" width="20" height="12" rx="2" /><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10" /></svg>;
    case "general":
      return <svg {...base(size)}><path d="M4 6h16M4 12h16M4 18h16" /><circle cx="9" cy="6" r="1.6" fill="currentColor" /><circle cx="15" cy="12" r="1.6" fill="currentColor" /><circle cx="8" cy="18" r="1.6" fill="currentColor" /></svg>;
    case "diagnostics":
      return <svg {...base(size)}><path d="M3 12h4l2-6 4 12 2-6h6" /></svg>;
    case "history":
      return <svg {...base(size)}><path d="M3 12a9 9 0 1 0 3-6.7" /><path d="M3 4v5h5" /><path d="M12 8v4l3 2" /></svg>;
    case "security":
      return <svg {...base(size)}><path d="M12 3 4 6v6c0 5 3.4 8.4 8 9 4.6-.6 8-4 8-9V6z" /><path d="m9 12 2 2 4-4" /></svg>;
    case "permissions":
      return <svg {...base(size)}><circle cx="8" cy="14" r="4" /><path d="m11 11 8-8M16 6l2 2M14 8l2 2" /></svg>;
    case "encryption":
      return <svg {...base(size)}><rect x="4" y="10" width="16" height="11" rx="2" /><path d="M8 10V7a4 4 0 0 1 8 0v3" /><circle cx="12" cy="15.5" r="1.2" /></svg>;
    case "speech":
      return <svg {...base(size)}><rect x="9" y="3" width="6" height="11" rx="3" /><path d="M5 11a7 7 0 0 0 14 0M12 18v3" /></svg>;
    case "inking":
      return <svg {...base(size)}><path d="m4 20 4-1 11-11-3-3L5 16z" /><path d="m13 6 3 3" /></svg>;
    case "searchperm":
      return <svg {...base(size)}><circle cx="11" cy="11" r="6" /><path d="m20 20-4-4" /><path d="M11 8v3l2 1" /></svg>;
    case "searchwindows":
      return <svg {...base(size)}><circle cx="10" cy="10" r="6" /><path d="m20 20-5.5-5.5" /><path d="M7 10h6" /></svg>;
    case "mouse":
      return <svg {...base(size)}><rect x="6" y="3" width="12" height="18" rx="6" /><path d="M12 7v4" /></svg>;
    case "keyboard":
      return <svg {...base(size)}><rect x="2" y="6" width="20" height="12" rx="2" /><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M8 14h8" /></svg>;
    case "bluetooth":
      return <svg {...base(size)}><path d="m7 7 10 10-5 5V2l5 5L7 17" /></svg>;
    case "printer":
      return <svg {...base(size)}><path d="M6 9V3h12v6" /><rect x="3" y="9" width="18" height="8" rx="2" /><rect x="6" y="14" width="12" height="7" /></svg>;
    case "devices":
      return <svg {...base(size)}><rect x="2" y="5" width="13" height="10" rx="1.5" /><rect x="17" y="8" width="5" height="11" rx="1" /><path d="M6 19h6" /></svg>;
    case "touchpad":
      return <svg {...base(size)}><rect x="3" y="5" width="18" height="14" rx="2" /><path d="M3 15h18M12 15v4" /></svg>;
    case "usb":
      return <svg {...base(size)}><path d="M12 21V4" /><path d="m9 7 3-3 3 3" /><path d="M12 14 7 11V8" /><circle cx="7" cy="7" r="1" /><path d="M12 12l5-3v-2" /><rect x="15.8" y="5" width="2.4" height="2.4" /></svg>;
    case "camera":
      return <svg {...base(size)}><path d="M4 8h3l2-3h6l2 3h3v11H4z" /><circle cx="12" cy="13" r="3.5" /></svg>;
    case "autoplay":
      return <svg {...base(size)}><circle cx="12" cy="12" r="9" /><path d="m10 8 6 4-6 4z" /></svg>;
    case "pen":
      return <svg {...base(size)}><path d="m14 4 6 6-11 11H3v-6z" /><path d="m12 6 6 6" /></svg>;
    case "touch":
      return <svg {...base(size)}><path d="M9 11V5a2 2 0 0 1 4 0v6" /><path d="M13 9a2 2 0 0 1 4 0v2a2 2 0 0 1 4 0v4a6 6 0 0 1-6 6h-2a6 6 0 0 1-5-3l-3-4a2 2 0 0 1 3-2l1 1" /></svg>;
    case "proxy":
      return <svg {...base(size)}><circle cx="6" cy="12" r="3" /><circle cx="18" cy="6" r="3" /><circle cx="18" cy="18" r="3" /><path d="m8.5 10.5 7-3M8.5 13.5l7 3" /></svg>;
    case "dns":
      return <svg {...base(size)}><ellipse cx="12" cy="5" rx="8" ry="3" /><path d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5" /><path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3" /></svg>;
    case "wifi":
      return <svg {...base(size)}><path d="M2 9a15 15 0 0 1 20 0M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0" /><circle cx="12" cy="19" r=".8" fill="currentColor" /></svg>;
    case "vpn":
      return <svg {...base(size)}><path d="M12 3 4 6v6c0 5 3.4 8.4 8 9 4.6-.6 8-4 8-9V6z" /><rect x="9" y="11" width="6" height="5" rx="1" /><path d="M10.5 11V9.8a1.5 1.5 0 0 1 3 0V11" /></svg>;
    case "ethernet":
      return <svg {...base(size)}><rect x="4" y="4" width="16" height="11" rx="1.5" /><path d="M8 15v3M12 15v5M16 15v3M7 8h2M11 8h2M15 8h2" /></svg>;
    case "dialup":
      return <svg {...base(size)}><path d="M5 4h4l2 5-2.5 1.5a11 11 0 0 0 5 5L15 13l5 2v4a2 2 0 0 1-2 2A16 16 0 0 1 3 6a2 2 0 0 1 2-2z" /></svg>;
    case "airplane":
      return <svg {...base(size)}><path d="M21 15.5 13.5 11V5a1.5 1.5 0 0 0-3 0v6L3 15.5V17l7.5-2v4l-2 1.5V22l3.5-1 3.5 1v-1.5L13.5 19v-4l7.5 2z" /></svg>;
    case "hotspot":
      return <svg {...base(size)}><circle cx="12" cy="12" r="2" /><path d="M8.5 8.5a5 5 0 0 0 0 7M15.5 8.5a5 5 0 0 1 0 7M5.5 5.5a9 9 0 0 0 0 13M18.5 5.5a9 9 0 0 1 0 13" /></svg>;
    case "advancednet":
      return <svg {...base(size)}><circle cx="12" cy="12" r="9" /><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" /><circle cx="18" cy="18" r="3.2" fill="var(--bg-card, #fff)" /><path d="M18 16.5v3M16.5 18h3" /></svg>;
    case "datausage":
      return <svg {...base(size)}><path d="M4 20V10M10 20V4M16 20v-7M22 20H2" /></svg>;
    case "signin":
      return <svg {...base(size)}><path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4" /><path d="m10 17 5-5-5-5M15 12H3" /></svg>;
    case "yourinfo":
      return <svg {...base(size)}><circle cx="12" cy="8" r="4" /><path d="M4 21c0-4 3.6-6.5 8-6.5s8 2.5 8 6.5" /></svg>;
    case "family":
      return <svg {...base(size)}><circle cx="8" cy="8" r="3" /><circle cx="17" cy="10" r="2.2" /><path d="M2 20c0-3.3 2.7-5.5 6-5.5s6 2.2 6 5.5M15 15c3 0 6 1.6 6 4.5" /></svg>;
    case "workschool":
      return <svg {...base(size)}><rect x="3" y="7" width="18" height="13" rx="2" /><path d="M9 7V5a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2M3 12h18" /></svg>;
    case "backup":
      return <svg {...base(size)}><path d="M7 18a4 4 0 0 1-.5-8A6 6 0 0 1 18 8.5 4.5 4.5 0 0 1 17.5 18" /><path d="M12 12v7M9.5 16.5 12 19l2.5-2.5" /></svg>;
    case "otherusers":
      return <svg {...base(size)}><circle cx="9" cy="8" r="3.5" /><path d="M2.5 20c0-3.5 3-5.5 6.5-5.5s6.5 2 6.5 5.5" /><path d="M19 8v6M16 11h6" /></svg>;
    case "email":
      return <svg {...base(size)}><rect x="3" y="5" width="18" height="14" rx="2" /><path d="m3 7 9 6 9-6" /></svg>;
    case "linkeddevices":
      return <svg {...base(size)}><path d="M10 13a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1" /><path d="M14 11a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1" /></svg>;
    case "datetime":
      return <svg {...base(size)}><rect x="3" y="5" width="18" height="16" rx="2" /><path d="M3 10h18M8 3v4M16 3v4" /><path d="M12 13v3l2 1" /></svg>;
    case "language":
      return <svg {...base(size)}><circle cx="12" cy="12" r="9" /><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" /></svg>;
    case "typing":
      return <svg {...base(size)}><rect x="2" y="6" width="20" height="12" rx="2" /><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M6 14h.01M18 14h.01M9 14h6" /></svg>;
    case "gamemode":
      return <svg {...base(size)}><rect x="2" y="6" width="20" height="12" rx="4" /><path d="M6 12h4M8 10v4M15 11h.01M18 13h.01" /></svg>;
    case "gamebar":
      return <svg {...base(size)}><rect x="3" y="4" width="18" height="16" rx="2" /><path d="M3 9h18M7 6.5h.01M10 6.5h.01" /><path d="m10 13 4 2.5-4 2.5z" /></svg>;
    case "graphics":
      return <svg {...base(size)}><rect x="5" y="5" width="14" height="14" rx="2" /><rect x="9" y="9" width="6" height="6" /><path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3" /></svg>;
    case "xboxnet":
      return <svg {...base(size)}><circle cx="12" cy="12" r="9" /><path d="M5 6c3 2 4 6 3 12M19 6c-3 2-4 6-3 12M4 15c5-2 11-2 16 0" /></svg>;
    case "textsize":
      return <svg {...base(size)}><path d="M3 18 8 6l5 12M4.8 14h6.4" /><path d="M15 18l3-7 3 7M16 16h4" /></svg>;
    case "vision":
      return <svg {...base(size)}><path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z" /><circle cx="12" cy="12" r="3" /></svg>;
    case "narrator":
      return <svg {...base(size)}><circle cx="10" cy="5" r="2" /><path d="m4 9 6 2 5-2M10 11v5M7 21l3-5 3 5" /><path d="M17 8a4 4 0 0 1 0 6M19.5 6a7 7 0 0 1 0 10" /></svg>;
    case "magnifier":
      return <svg {...base(size)}><circle cx="10" cy="10" r="6" /><path d="m20 20-5.5-5.5M10 7v6M7 10h6" /></svg>;
    case "contrast":
      return <svg {...base(size)}><circle cx="12" cy="12" r="9" /><path d="M12 3v18a9 9 0 0 0 0-18z" fill="currentColor" /></svg>;
    case "interaction":
      return <svg {...base(size)}><path d="M4 12h16M12 4v16" /><path d="m8 8 4-4 4 4M8 16l4 4 4-4M8 8l-4 4 4 4M16 8l4 4-4 4" /></svg>;
    case "hearing":
      return <svg {...base(size)}><path d="M6 9a6 6 0 1 1 12 0c0 3-2 4-3 6s-1 5-4 5a3 3 0 0 1-3-3" /><path d="M9.5 9a2.5 2.5 0 0 1 5 0" /></svg>;
    case "captions":
      return <svg {...base(size)}><rect x="3" y="5" width="18" height="14" rx="2" /><path d="M10 10.5a2 2 0 1 0 0 3M17 10.5a2 2 0 1 0 0 3" /></svg>;
    case "textcursor":
      return <svg {...base(size)}><path d="M9 4h6M9 20h6M12 4v16" /><path d="M4 9v6M20 9v6" /></svg>;
    case "pointer":
      return <svg {...base(size)}><path d="m5 3 14 8-6 1.5L10 19z" /></svg>;
    case "eyecontrol":
      return <svg {...base(size)}><path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z" /><circle cx="12" cy="12" r="3" fill="currentColor" /><path d="M12 2v2M12 20v2" /></svg>;
    case "wuadvanced":
      return <svg {...base(size)}><path d="M4 7h10M18 7h2M4 17h4M12 17h8" /><circle cx="16" cy="7" r="2" /><circle cx="10" cy="17" r="2" /></svg>;
    case "delivery":
      return <svg {...base(size)}><path d="M12 3v11M8 10l4 4 4-4" /><path d="M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4" /><circle cx="4" cy="6" r="1.5" /><circle cx="20" cy="6" r="1.5" /></svg>;
    case "windowsupdate":
      return <svg {...base(size)}><path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" /><path d="M3 3v5h5" /><path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" /><path d="M16 16h5v5" /></svg>;
    case "otheroptions":
      return <svg {...base(size)}><circle cx="5" cy="12" r="1.6" fill="currentColor" /><circle cx="12" cy="12" r="1.6" fill="currentColor" /><circle cx="19" cy="12" r="1.6" fill="currentColor" /></svg>;
    case "updatehistory":
      return <svg {...base(size)}><path d="M3 12a9 9 0 1 0 3-6.7" /><path d="M3 4v5h5" /><path d="M12 8v4l3 2" /></svg>;
    case "insider":
      return <svg {...base(size)}><path d="M9 3h6M10 3v6l-5 9a2 2 0 0 0 1.8 3h10.4A2 2 0 0 0 19 18l-5-9V3" /><path d="M7.5 15h9" /></svg>;
    case "policy":
      return <svg {...base(size)}><path d="M12 3 4 6v6c0 5 3.4 8.4 8 9 4.6-.6 8-4 8-9V6z" /><path d="M12 8v4M12 15h.01" /></svg>;
    case "netmaint":
      return <svg {...base(size)}><path d="M14.7 6.3a4 4 0 0 0-5.4 5.4L3 18l3 3 6.3-6.3a4 4 0 0 0 5.4-5.4l-2.6 2.6-2.4-2.4z" /></svg>;
    case "shell":
      return <svg {...base(size)}><rect x="3" y="4" width="18" height="16" rx="2" /><path d="m7 9 3 3-3 3M12 15h5" /></svg>;
    case "controlpanel":
      return <svg {...base(size)}><rect x="3" y="3" width="18" height="18" rx="2" /><path d="M3 9h18M9 9v12" /><path d="M12 13h6M12 17h4" /></svg>;
    case "maintenance":
      return <svg {...base(size)}><circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" /></svg>;
    case "hotkey":
      return <svg {...base(size)}><rect x="2" y="6" width="20" height="12" rx="2" /><path d="M6 10h2M11 10h2M16 10h2M7 14h10" /></svg>;
    case "protocol":
      return <svg {...base(size)}><path d="M10 13a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1" /><path d="M14 11a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1" /></svg>;
    case "resident":
      return <svg {...base(size)}><path d="M12 3v9" /><path d="M6.3 6.3a8 8 0 1 0 11.4 0" /></svg>;
    case "shortcut":
      return <svg {...base(size)}><path d="M14 4h6v6" /><path d="M20 4 11 13" /><path d="M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5" /></svg>;
    case "apps":
      return <svg {...base(size)}><rect x="3" y="3" width="7" height="7" rx="1.5" /><rect x="14" y="3" width="7" height="7" rx="1.5" /><rect x="3" y="14" width="7" height="7" rx="1.5" /><rect x="14" y="14" width="7" height="7" rx="1.5" /></svg>;
    case "defaults":
      return <svg {...base(size)}><path d="m12 3 2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z" /></svg>;
    case "optional":
      return <svg {...base(size)}><path d="M12 3v18M3 12h18" /><rect x="4" y="4" width="16" height="16" rx="3" /></svg>;
    case "advanced":
      return <svg {...base(size)}><path d="M4 8h16M4 16h16" /><circle cx="9" cy="8" r="2" /><circle cx="15" cy="16" r="2" /></svg>;
    case "maps":
      return <svg {...base(size)}><path d="m3 6 6-3 6 3 6-3v15l-6 3-6-3-6 3z" /><path d="M9 3v15M15 6v15" /></svg>;
    case "video":
      return <svg {...base(size)}><rect x="3" y="5" width="18" height="14" rx="2" /><path d="m10 9 5 3-5 3z" /></svg>;
    case "activation":
      return <svg {...base(size)}><circle cx="12" cy="12" r="9" /><path d="m8 12 3 3 5-6" /></svg>;
    case "troubleshoot":
      return <svg {...base(size)}><path d="M14.7 6.3a4 4 0 0 0-5.4 5.4L3 18l3 3 6.3-6.3a4 4 0 0 0 5.4-5.4l-2.6 2.6-2.4-2.4z" /><path d="M17 3v3M21 5l-2 2" /></svg>;
    case "recovery":
      return <svg {...base(size)}><path d="M3 12a9 9 0 1 0 3-6.7" /><path d="M3 4v5h5" /></svg>;
    case "project":
      return <svg {...base(size)}><rect x="2" y="4" width="14" height="10" rx="1.5" /><path d="M6 18h6" /><path d="M18 9h4M20 7v4" /><rect x="17" y="14" width="5" height="7" rx="1" /></svg>;
    case "remote":
      return <svg {...base(size)}><rect x="2" y="4" width="20" height="13" rx="2" /><path d="M8 21h8M12 17v4" /><path d="m9 10 2 2 4-4" /></svg>;
    case "share":
      return <svg {...base(size)}><circle cx="18" cy="5" r="2.5" /><circle cx="6" cy="12" r="2.5" /><circle cx="18" cy="19" r="2.5" /><path d="m8.2 10.8 7.6-4.6M8.2 13.2l7.6 4.6" /></svg>;
    case "developer":
      return <svg {...base(size)}><path d="m8 7-5 5 5 5M16 7l5 5-5 5M14 4l-4 16" /></svg>;
    case "themedesktop":
      return <svg {...base(size)}><rect x="3" y="4" width="18" height="13" rx="2" /><path d="M8 21h8M12 17v4" /><path d="M3 13h18" /></svg>;
    case "advsys":
      return <svg {...base(size)}><rect x="3" y="4" width="18" height="16" rx="2" /><path d="M3 8h18" /><circle cx="12" cy="14" r="2.5" /><path d="M12 10.5v1M12 16.5v1M8.5 14h1M14.5 14h1" /></svg>;
    case "privacygeneral":
      return <svg {...base(size)}><path d="M12 3 4 6v6c0 5 3.4 8.4 8 9 4.6-.6 8-4 8-9V6z" /><circle cx="12" cy="10" r="1.8" /><path d="M12 12v4" /></svg>;
    case "securitycenter":
      return <svg {...base(size)}><rect x="3" y="4" width="18" height="16" rx="2" /><path d="M12 7.5 8.5 9v2.5c0 2.2 1.5 3.8 3.5 4.2 2-.4 3.5-2 3.5-4.2V9z" /></svg>;
    case "penink":
      return <svg {...base(size)}><path d="m15 3 6 6-9 9H6v-6z" /><path d="M3 21c3-1 5 1 8 0s5 1 8 0" /></svg>;
    case "aboutpc":
      return <svg {...base(size)}><circle cx="12" cy="12" r="9" /><path d="M12 11v5M12 8h.01" /></svg>;
    case "mobiledevices":
      return <svg {...base(size)}><rect x="7" y="2" width="10" height="20" rx="2" /><path d="M11 18h2" /><path d="M3 8v8M21 8v8" /></svg>;
    default:
      return <CategoryIcon id={id} size={size} />;
  }
};
