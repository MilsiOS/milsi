<script setup lang="ts">
import { useData } from 'vitepress'
import DefaultTheme from 'vitepress/theme-without-fonts'

import LanguageSwitch from './LanguageSwitch.vue'
import RepositoryLink from './RepositoryLink.vue'
import SectionLabel from './SectionLabel.vue'

const { theme } = useData()
</script>

<template>
  <DefaultTheme.Layout>
    <template #nav-bar-title-after>
      <span class="release">{{ theme.version }}</span>
    </template>
    <template #nav-bar-content-after>
      <LanguageSwitch />
    </template>
    <template #doc-before>
      <SectionLabel />
    </template>
    <template #layout-bottom>
      <RepositoryLink />
    </template>
  </DefaultTheme.Layout>
</template>
