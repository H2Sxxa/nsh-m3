import { colorScheme, Text, type JSX } from "nsh";
import { Card, M3 } from "nsh-m3";

export const row = { flexDirection: "row", flexWrap: "wrap", gap: 12, alignItems: "center" } as const;

export function Section(props: { title: string; children: JSX.Element }) {
  return (
    <Card variant={colorScheme() === "light" ? "outlined" : "elevated"} elevation={0} shape="extraLarge" style={{ padding: 20, gap: 16 }}>
      <Text style={{ ...M3.typography("titleMedium"), fontWeight: 600 }}>{props.title}</Text>
      {props.children}
    </Card>
  );
}
