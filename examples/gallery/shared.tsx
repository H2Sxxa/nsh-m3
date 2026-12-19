import { Text, View, type JSX } from "nsh";
import { Card, M3 } from "nsh-m3";

export const row = { flexDirection: "row", flexWrap: "wrap", gap: 12, alignItems: "center" } as const;

export function Section(props: { title: string; children: JSX.Element }) {
  return (
    <View style={{ gap: 12 }}>
      <Text style={M3.typography("titleMedium")}>{props.title}</Text>
      <Card variant="elevated" elevation={0} radius={20} style={{ padding: 20, gap: 16 }}>
        {props.children}
      </Card>
    </View>
  );
}

const iconPaths = {
  menu: "M4 6h16 M4 12h16 M4 18h16",
  close: "M6 6l12 12 M18 6L6 18",
  sidebar: "M3 4h18v16H3Z M9 4v16",
  button: "M7 6h10a6 6 0 0 1 0 12H7A6 6 0 0 1 7 6Z M10 12h4",
  icon: "M12 2l3 6.5 7 .8-5.2 5 1.4 7L12 18l-6.2 3.3 1.4-7-5.2-5 7-.8Z",
  card: "M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2Z M3 10h18",
  layers: "M2 7l10-5 10 5-10 5Z M2 12l10 5 10-5 M2 17l10 5 10-5",
  palette: "M12 3a9 9 0 1 0 0 18c3 0-1-6 4-6h2c5 0 4-12-6-12Z M7 11h.1 M10 7h.1 M15 8h.1",
  type: "M3 7V4h18v3 M12 4v16 M8 20h8",
  shape: "M4 4h8a8 8 0 0 1 8 8v8H4Z",
  motion: "M2 8h5 M3 12h3 M2 16h5 M22 12a6 6 0 1 1-12 0 6 6 0 1 1 12 0",
  moon: "M20.5 14A9 9 0 0 1 10 3.5 9 9 0 1 0 20.5 14Z",
  sun: "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0 M12 1v2 M12 21v2 M1 12h2 M21 12h2 M4 4l1.5 1.5 M18.5 18.5L20 20 M4 20l1.5-1.5 M18.5 5.5L20 4",
  add: "M5 12h14 M12 5v14",
  remove: "M5 12h14",
  reset: "M4 10a8 8 0 1 1 1 7 M4 4v6h6",
} as const;

export type IconName = keyof typeof iconPaths;

export function icon(name: IconName, size: number | "100%" = "100%") {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
    <path d="${iconPaths[name]}" fill="none" stroke="black" stroke-width="2"
      stroke-linecap="round" stroke-linejoin="round"/>
  </svg>`;
  return {
    src: "data:image/svg+xml," + encodeURIComponent(svg),
    style: { width: size, height: size, tintColor: "currentColor" },
  } as const;
}
