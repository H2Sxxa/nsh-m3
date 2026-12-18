import { colorScheme, mount, setColorScheme, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button } from "nsh-m3";

function Gallery() {
  const dark = () => colorScheme() === "dark";
  const selected = signal("filled");
  return (
    <View style={{
      flex: 1, padding: 28, gap: 20, justifyContent: "center",
      backgroundColor: dark() ? "#141318" : "#fdf8ff",
    }}>
      <Text style={{ fontSize: 26, fontWeight: "600", color: dark() ? "#e7e1ec" : "#1d1b20" }}>
        Buttons
      </Text>
      <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 12 }}>
        {(["filled", "tonal", "outlined", "text"] as const).map((variant) => (
          <Button
            label={variant[0].toUpperCase() + variant.slice(1)}
            variant={variant}
            onPress={() => selected.set(variant)}
          />
        ))}
        <Button label="Disabled" disabled />
      </View>
      <View style={{ flexDirection: "row", alignItems: "center", gap: 16 }}>
        <Text style={{ color: dark() ? "#cac4d0" : "#49454f" }}>
          {() => "Selected variant: " + selected()}
        </Text>
        <Button
          variant="text"
          label={dark() ? "Light theme" : "Dark theme"}
          onPress={() => setColorScheme(dark() ? "light" : "dark")}
        />
      </View>
    </View>
  );
}

mount(() => <Window id="main" title="NSH M3 Gallery">{Gallery}</Window>);
