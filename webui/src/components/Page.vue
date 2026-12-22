<script setup>
// 页面骨架：大标题随滚动收起到顶栏；二级页面显示返回按钮
import { computed, ref } from 'vue';
import { MiuixIcon, MiuixIconButton, MiuixScrollArea, MiuixTopAppBar } from 'miuix-vue';
import { Back, Close } from 'miuix-vue/icons';

const props = defineProps({
  title: { type: String, required: true },
  subtitle: { type: String, default: '' },
  /** 二级页面的导航按钮：back / close；主页面留空 */
  nav: { type: String, default: '' },
});
const emit = defineEmits(['back']);

const scroller = ref(null);
const top = ref(0);
const onScroll = () => { top.value = scroller.value?.getScrollTop() ?? 0; };
const collapsed = computed(() => !!props.nav || top.value > 36);

defineExpose({ scrollToTop: () => scroller.value?.setScrollTop(0) });
</script>

<template>
  <div class="page">
    <div class="page-bar" :class="{ collapsed, lifted: top > 4 }">
      <MiuixTopAppBar :title="title">
        <template v-if="nav" #navigation>
          <MiuixIconButton :aria-label="nav === 'close' ? '关闭' : '返回'" @click="emit('back')">
            <MiuixIcon :icon="nav === 'close' ? Close : Back" />
          </MiuixIconButton>
        </template>
        <template #actions><slot name="actions" /></template>
      </MiuixTopAppBar>
      <slot name="bar" />
    </div>
    <MiuixScrollArea ref="scroller" class="page-body" @scroll.capture="onScroll">
      <div class="page-content" :class="{ sub: nav }">
        <header v-if="!nav" class="page-title">
          <h1>{{ title }}</h1>
          <p v-if="subtitle">{{ subtitle }}</p>
        </header>
        <slot />
      </div>
    </MiuixScrollArea>
  </div>
</template>
