<script setup>
import { computed, ref, watch } from 'vue';
import { MiuixButton, MiuixDialog } from 'miuix-vue';
import Glyph from './Glyph.vue';
import { dialog, finishDialog } from '../overlay.js';

// 关闭动画期间保留最后的内容
const shown = ref(null);
watch(dialog, (d) => { if (d) shown.value = d; });
const open = computed(() => !!dialog.value);
</script>

<template>
  <MiuixDialog :model-value="open" :title="shown?.title" @update:model-value="!$event && dialog && finishDialog(dialog.dismiss)">
    <p v-if="shown?.body" class="dlg-body">{{ shown.body }}</p>
    <div v-if="shown?.options" class="dlg-options">
      <button v-for="o in shown.options" :key="o.value" type="button" :class="{ danger: o.danger }" @click="finishDialog(o.value)">
        <Glyph :name="o.icon" :size="22" />{{ o.label }}
      </button>
    </div>
    <div class="dlg-actions">
      <MiuixButton v-if="shown?.cancel" @click="finishDialog(shown.dismiss)">{{ shown.cancel }}</MiuixButton>
      <MiuixButton v-if="!shown?.options" type="primary" :class="{ 'btn-danger': shown?.danger }" @click="finishDialog(true)">{{ shown?.ok }}</MiuixButton>
    </div>
  </MiuixDialog>
</template>
