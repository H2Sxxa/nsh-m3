import { signal, View } from "nsh";
import { Avatar, Chip, Icon } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function ChipPage() {
  const filters = signal<string[]>(["rust", "m3e"]);
  const elevatedFilters = signal<string[]>(["spatial"]);
  const tags = signal<string[]>(["Native", "Expressive", "Spring"]);
  const selectedTag = signal<string | null>("Expressive");
  const people = signal<string[]>(["Ada Lovelace", "Grace Hopper"]);

  const toggleFilter = (id: string) => {
    const next = filters().includes(id) ? filters().filter((f) => f !== id) : [...filters(), id];
    filters.set(next);
  };

  const toggleElevated = (id: string) => {
    const next = elevatedFilters().includes(id)
      ? elevatedFilters().filter((f) => f !== id)
      : [...elevatedFilters(), id];
    elevatedFilters.set(next);
  };

  return (
    <>
      <Section
        title="Filter chips (M3E Outlined & Elevated)"
        code={() =>
          `<Chip variant="filter" label="Rust" selected={${filters().includes("rust")}} />\n<Chip variant="filter" label="Spatial" elevated selected={${elevatedFilters().includes("spatial")}} />`
        }
      >
        <View style={{ gap: 12 }}>
          <View style={{ ...row, gap: 8 }}>
            {["rust", "m3e", "tsx", "spring"].map((id) => (
              <Chip
                variant="filter"
                label={id.toUpperCase()}
                selected={filters().includes(id)}
                onPress={() => toggleFilter(id)}
              />
            ))}
          </View>
          <View style={{ ...row, gap: 8 }}>
            {["spatial", "effects", "shapes"].map((id) => (
              <Chip
                variant="filter"
                elevated
                label={id[0].toUpperCase() + id.slice(1)}
                selected={elevatedFilters().includes(id)}
                onPress={() => toggleElevated(id)}
              />
            ))}
          </View>
        </View>
      </Section>

      <Section
        title="Input chips (M3E Default & Avatar)"
        code={`<Chip variant="input" label="Expressive" selected closeable />\n<Chip variant="input" label="Ada Lovelace" avatar={<Avatar name="Ada Lovelace" size="extraSmall" />} closeable />`}
      >
        <View style={{ gap: 12 }}>
          <View style={{ ...row, gap: 8 }}>
            {tags().map((tag) => (
              <Chip
                variant="input"
                label={tag}
                selected={selectedTag() === tag}
                closeable
                onPress={() => selectedTag.set(selectedTag() === tag ? null : tag)}
                onClose={() => tags.set(tags().filter((t) => t !== tag))}
              />
            ))}
          </View>
          <View style={{ ...row, gap: 8 }}>
            {people().map((person) => (
              <Chip
                variant="input"
                label={person}
                avatar={<Avatar name={person} size="extraSmall" />}
                closeable
                onClose={() => people.set(people().filter((p) => p !== person))}
              />
            ))}
          </View>
        </View>
      </Section>

      <Section
        title="Assist & Suggestion chips (Baseline)"
        code={`<Chip variant="assist" label="Schedule" elevated />\n<Chip variant="suggestion" label="Explore M3E" />`}
      >
        <View style={{ ...row, gap: 8 }}>
          <Chip
            variant="assist"
            label="Schedule"
            elevated
            leadingIcon={<Icon source={outlined.EVENT} size={18} />}
          />
          <Chip variant="suggestion" label="Explore M3E" />
        </View>
      </Section>
    </>
  );
}
