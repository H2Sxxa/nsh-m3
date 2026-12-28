import { signal, Text, View } from "nsh";
import { Button, Icon, M3, Slider, type SliderSize, type SliderValue } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function SliderPage() {
  const continuous = signal<SliderValue>(48);
  const discrete = signal<SliderValue>(60);
  const centeredVal = signal<SliderValue>(15);
  const insetVolume = signal<SliderValue>(62);
  const playback = signal<SliderValue>(38);
  const playing = signal(true);
  const range = signal<SliderValue>([25, 75]);
  const vertical = signal<SliderValue>(65);
  const sizes: SliderSize[] = ["extraSmall", "small", "medium", "large", "extraLarge"];

  const formatRange = (v: SliderValue) =>
    Array.isArray(v) ? `${Math.round(v[0])} – ${Math.round(v[1])}` : `${Math.round(v)}`;

  return (
    <>
      <Section
        title="Standard & discrete ticks"
        code={() =>
          `<Slider value={${Math.round(Number(continuous()))}} step={0} onChange={({ value }) => continuous.set(value)} />\n<Slider value={${Math.round(Number(discrete()))}} step={10} ticks onChange={({ value }) => discrete.set(value)} />`
        }
      >
        <View style={{ gap: 20 }}>
          <View style={{ gap: 6 }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              {() => `Continuous · ${formatRange(continuous())}`}
            </Text>
            <Slider
              value={continuous()}
              step={0}
              onChange={({ value }) => continuous.set(value)}
              accessibilityLabel="Volume"
            />
          </View>
          <View style={{ gap: 6 }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              {() => `Discrete (step 10, ticks) · ${formatRange(discrete())}`}
            </Text>
            <Slider
              value={discrete()}
              step={10}
              ticks
              onChange={({ value }) => discrete.set(value)}
              accessibilityLabel="Brightness"
            />
          </View>
        </View>
      </Section>

      <Section
        title="Centered & Inset Icon (M3E)"
        code={() =>
          `<Slider value={${Math.round(Number(centeredVal()))}} min={-50} max={50} centered ticks step={10} />\n<Slider value={${Math.round(Number(insetVolume()))}} size="large" icon={<Icon source={outlined.VOLUME_UP} size={24} />} />`
        }
      >
        <View style={{ gap: 20 }}>
          <View style={{ gap: 6 }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              {() => `Centered (-50 .. 50) · ${Number(centeredVal()) > 0 ? "+" : ""}${formatRange(centeredVal())}`}
            </Text>
            <Slider
              value={centeredVal()}
              min={-50}
              max={50}
              step={5}
              centered
              ticks
              size="small"
              onChange={({ value }) => centeredVal.set(value)}
              accessibilityLabel="Balance"
            />
          </View>
          <View style={{ gap: 6 }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              {() => `Large with adaptive inset icon · ${formatRange(insetVolume())}%`}
            </Text>
            <Slider
              value={insetVolume()}
              step={0}
              size="large"
              icon={<Icon source={outlined.VOLUME_UP} size={24} />}
              onChange={({ value }) => insetVolume.set(value)}
              accessibilityLabel="Media volume"
            />
          </View>
        </View>
      </Section>

      <Section
        title="Wavy media scrubber"
        code={() =>
          `<Slider\n  value={${Math.round(Number(playback()))}}\n  step={0}\n  wavy\n  playing={${playing()}}\n  onChange={({ value }) => playback.set(value)}\n/>`
        }
      >
        <View style={{ gap: 14 }}>
          <View style={{ ...row, gap: 12 }}>
            <Button
              label={playing() ? "Pause" : "Play"}
              variant="tonal"
              leadingIcon={<Icon source={playing() ? outlined.PAUSE : outlined.PLAY_ARROW} size={18} />}
              onPress={() => playing.set(!playing())}
            />
            <Text class="text-m3-on-surface-variant" style={M3.typography("labelLarge")}>
              {() => `${Math.round(Number(playback()))}% · ${playing() ? "Playing" : "Paused"}`}
            </Text>
          </View>
          <Slider
            value={playback()}
            step={0}
            wavy
            playing={playing()}
            onChange={({ value }) => playback.set(value)}
            accessibilityLabel="Playback position"
          />
        </View>
      </Section>

      <Section
        title="M3 Expressive sizes"
        code={`<Slider defaultValue={55} size="extraSmall" />\n<Slider defaultValue={55} size="small" />\n<Slider defaultValue={55} size="medium" />\n<Slider defaultValue={55} size="large" />\n<Slider defaultValue={55} size="extraLarge" />`}
      >
        <View style={{ gap: 16 }}>
          {sizes.map((size) => (
            <View style={{ gap: 6 }}>
              <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
                {size}
              </Text>
              <Slider defaultValue={55} size={size} accessibilityLabel={`Slider ${size}`} />
            </View>
          ))}
        </View>
      </Section>

      <Section
        title="Range, vertical & disabled"
        code={() => {
          const r = range();
          const rangeText = Array.isArray(r) ? `[${Math.round(r[0])}, ${Math.round(r[1])}]` : String(r);
          return `<Slider value={${rangeText}} onChange={({ value }) => range.set(value)} />\n<Slider value={${Math.round(Number(vertical()))}} axis="vertical" size="small" />\n<Slider defaultValue={40} disabled />`;
        }}
      >
        <View style={{ gap: 20 }}>
          <View style={{ gap: 6 }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              {() => `Range · ${formatRange(range())}`}
            </Text>
            <Slider
              value={range()}
              onChange={({ value }) => range.set(value)}
              accessibilityLabel="Maximum price"
              startAccessibilityLabel="Minimum price"
            />
          </View>

          <View style={{ ...row, gap: 32, alignItems: "flex-end" }}>
            <View style={{ alignItems: "center", gap: 8 }}>
              <Slider
                value={vertical()}
                axis="vertical"
                size="small"
                onChange={({ value }) => vertical.set(value)}
                accessibilityLabel="Vertical level"
              />
              <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
                {() => `Vertical · ${formatRange(vertical())}`}
              </Text>
            </View>

            <View style={{ flex: 1, minWidth: 180, gap: 8 }}>
              <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
                Disabled
              </Text>
              <Slider defaultValue={40} disabled accessibilityLabel="Disabled slider" />
            </View>
          </View>
        </View>
      </Section>
    </>
  );
}
