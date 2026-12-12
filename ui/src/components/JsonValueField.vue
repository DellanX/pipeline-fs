<template>
  <div>
    <textarea
      :value="text"
      :rows="rows"
      :placeholder="placeholder"
      spellcheck="false"
      class="w-full rounded-lg border bg-gray-50 px-3 py-2 font-mono text-xs text-gray-800 focus:border-indigo-500 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:bg-gray-950 dark:text-gray-200 dark:focus:bg-gray-900"
      :class="invalid
        ? 'border-red-400 dark:border-red-700'
        : 'border-gray-300 dark:border-gray-700'"
      :aria-invalid="invalid"
      @input="onInput"
    />
    <p v-if="invalid" class="mt-1 text-[11px] text-red-600 dark:text-red-400">
      Invalid JSON. The last valid value will be kept.
    </p>
  </div>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue';

const props = withDefaults(
  defineProps<{
    modelValue?: unknown;
    rows?: number;
    placeholder?: string;
  }>(),
  {
    rows: 3,
    placeholder: '{}',
  },
);

const emit = defineEmits<{
  'update:modelValue': [value: unknown];
}>();

const text = ref(toText(props.modelValue));
const invalid = ref(false);
let lastEmitted = props.modelValue;

watch(
  () => props.modelValue,
  (value) => {
    // Ignore the echo of a value emitted by this component. Comparing the
    // serialized form also accounts for reactive proxies wrapping the value.
    if (sameValue(value, lastEmitted)) return;
    text.value = toText(value);
    invalid.value = false;
    lastEmitted = value;
  },
);

function toText(value: unknown): string {
  if (value == null) return '';
  return JSON.stringify(value, null, 2);
}

function sameValue(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  try {
    return JSON.stringify(a) === JSON.stringify(b);
  } catch {
    return false;
  }
}

function onInput(event: Event) {
  text.value = (event.target as HTMLTextAreaElement).value;
  const raw = text.value.trim();

  if (raw === '') {
    invalid.value = false;
    lastEmitted = null;
    emit('update:modelValue', null);
    return;
  }

  try {
    const parsed = JSON.parse(raw);
    invalid.value = false;
    lastEmitted = parsed;
    emit('update:modelValue', parsed);
  } catch {
    invalid.value = true;
  }
}
</script>
