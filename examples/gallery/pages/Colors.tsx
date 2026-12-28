import { accentColor, cleanup, effect, setTheme, signal, Text, token, View } from "nsh";
import { Button, M3, type SchemeVariant } from "nsh-m3";
import { row, Section } from "../shared";
import { Variants } from "./Button";

const schemes: Record<SchemeVariant, string> = {
  tonalSpot: "Tonal spot",
  neutral: "Neutral",
  vibrant: "Vibrant",
  expressive: "Expressive",
  fidelity: "Fidelity",
};

const seeds = [
  ["System", null],
  ["Violet", "#6750a4"],
  ["Teal", "#008577"],
  ["Coral", "#d34d48"],
] as const;

export function galleryTheme() {
  const seed = signal<string | null>(null);
  const scheme = signal<SchemeVariant>("tonalSpot");
  const contrast = signal(0);
  let active = true;
  effect(() => {
    const next = M3.theme({
      seed: seed() ?? accentColor(),
      scheme: scheme(),
      contrast: contrast(),
    });
    Promise.resolve().then(() => {
      if (active) setTheme(next);
    });
  });
  cleanup(() => {
    active = false;
    setTheme(null);
  });
  return { seed, scheme, contrast };
}

export function ColorsPage(props: { theme: ReturnType<typeof galleryTheme> }) {
  const { seed, scheme, contrast } = props.theme;
  return (
    <>
      <Section title="Seed">
        <View style={row}>
          {seeds.map(([label, value]) => (
            <Button label={label} variant={seed() === value ? "filled" : "outlined"} onPress={() => seed.set(value)}
              leadingIcon={<View style={{ width: 16, height: 16, borderRadius: 8, borderWidth: 1,
                borderColor: "currentColor", backgroundColor: value ?? accentColor() ?? token("m3-primary") }} />} />
          ))}
        </View>
      </Section>
      <Section title="Scheme">
        <View style={row}>
          {(Object.keys(schemes) as SchemeVariant[]).map((value) => (
            <Button label={schemes[value]} variant={scheme() === value ? "tonal" : "text"} onPress={() => scheme.set(value)} />
          ))}
        </View>
      </Section>
      <Section title="Contrast">
        <View style={row}>
          {(["Standard", "Medium", "High"] as const).map((label, index) => (
            <Button label={label} variant={contrast() === index / 2 ? "tonal" : "text"} onPress={() => contrast.set(index / 2)} />
          ))}
        </View>
      </Section>
      <Variants />
      <Section title="Color roles">
        {(["primary", "secondary", "tertiary", "error"] as const).map((role) => (
          <View style={{ flexDirection: "row", gap: 6 }}>
            {([role, `${role}-container`] as const).map((name) => (
              <View style={{ flex: 1, borderRadius: 16, padding: 14, gap: 20, backgroundColor: token(`m3-${name}`) }}>
                <Text style={{ color: token(`m3-on-${name}`) }}>{name}</Text>
                <Text style={{ color: token(`m3-on-${name}`) }}>{token(`m3-${name}`)}</Text>
              </View>
            ))}
          </View>
        ))}
      </Section>
    </>
  );
}
