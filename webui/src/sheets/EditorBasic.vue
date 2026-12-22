<script setup>
import { MiuixInput } from 'miuix-vue';
import Glyph from '../components/Glyph.vue';
import CategoryList from '../components/CategoryList.vue';
import Section from '../components/Section.vue';
import { PROFILE_ICONS } from '../labels.js';
import { state } from '../store.js';

const { draft } = defineProps({ draft: { type: Object, required: true } });
</script>

<template>
  <Section title="名称与图标" plain>
    <MiuixInput v-model="draft.name" label="方案名称" maxlength="16" />
    <MiuixInput v-model="draft.desc" label="描述" :single-line="false" />
    <div class="card icon-pick" role="radiogroup" aria-label="图标">
      <button v-for="n in PROFILE_ICONS" :key="n" type="button" role="radio" :aria-checked="draft.icon === n" :aria-label="n" :class="{ on: draft.icon === n }" @click="draft.icon = n"><Glyph :name="n" /></button>
    </div>
  </Section>

  <Section title="日常场景">
    <CategoryList :map="draft.categories" />
    <template #hint>
      作用于游戏与跑分以外的场景。{{ state.cfg.guard.enabled ? `推迟或偏移后的触发温度不超过过热保护触发温度（${state.cfg.guard.trip}°C）。` : '' }}传感器定义、低电量保护与平台专用规则始终保留。
    </template>
  </Section>

  <Section title="游戏场景" hint="作用于游戏、跑分与高帧率场景，系统识别到游戏时自动进入。未单独设置的分类沿用日常场景。">
    <CategoryList :map="draft.game" game />
  </Section>
</template>
