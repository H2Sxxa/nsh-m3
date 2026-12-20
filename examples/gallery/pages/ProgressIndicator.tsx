import { signal, Text, View } from "nsh";
import {
  Button, CircularProgressIndicator, LinearProgressIndicator, M3,
} from "nsh-m3";
import { row, Section } from "../shared";

export function ProgressIndicatorPage() {
  const progress = signal(0.62);
  const wavy = signal(true);

  const step = (delta: number) => {
    progress.set(Math.max(0, Math.min(1, Math.round((progress() + delta) * 100) / 100)));
  };

  return (
    <>
      <Section title="Controls">
        <View style={row}>
          <Button label="-10%" variant="tonal" onPress={() => step(-0.1)} />
          <Button label="+10%" variant="tonal" onPress={() => step(0.1)} />
          <Button label="Reset" variant="outlined" onPress={() => progress.set(0)} />
          <Button
            label={wavy() ? "Style: Wavy" : "Style: Flat"}
            variant="filled"
            onPress={() => wavy.set(!wavy())}
          />
          <Text class="text-m3-on-surface-variant" style={M3.typography("labelLarge")}>
            {() => `${Math.round(progress() * 100)}%`}
          </Text>
        </View>
      </Section>

      <Section
        title="Linear progress"
        code={() =>
          `<LinearProgressIndicator value={${progress()}} wavy={${wavy()}} />\n<LinearProgressIndicator value={${progress()}} wavy={${wavy()}} thickness={8} amplitude={4} />\n<LinearProgressIndicator wavy={${wavy()}} />`
        }
      >
        <View style={{ gap: 16 }}>
          <View style={{ gap: 8 }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              Determinate
            </Text>
            <LinearProgressIndicator value={progress()} wavy={wavy()} accessibilityLabel="Download progress" />
          </View>
          <View style={{ gap: 8 }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              Determinate (thick 8px)
            </Text>
            <LinearProgressIndicator value={progress()} wavy={wavy()} thickness={8} amplitude={4} />
          </View>
          <View style={{ gap: 8 }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              Indeterminate
            </Text>
            <LinearProgressIndicator wavy={wavy()} accessibilityLabel="Syncing" />
          </View>
        </View>
      </Section>

      <Section
        title="Circular progress"
        code={() =>
          `<CircularProgressIndicator value={${progress()}} wavy={${wavy()}} />\n<CircularProgressIndicator value={${progress()}} wavy={${wavy()}} size={64} thickness={6} amplitude={2.2} />\n<CircularProgressIndicator wavy={${wavy()}} />`
        }
      >
        <View style={{ ...row, gap: 28 }}>
          <View style={{ alignItems: "center", gap: 8 }}>
            <CircularProgressIndicator value={progress()} wavy={wavy()} />
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              Determinate
            </Text>
          </View>
          <View style={{ alignItems: "center", gap: 8 }}>
            <CircularProgressIndicator value={progress()} wavy={wavy()} size={64} thickness={6} amplitude={2.2} />
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              Large 64px
            </Text>
          </View>
          <View style={{ alignItems: "center", gap: 8 }}>
            <CircularProgressIndicator wavy={wavy()} />
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              Indeterminate
            </Text>
          </View>
        </View>
      </Section>
    </>
  );
}
