import { defineComponent, h } from 'vue'

export const ObtainFallbackIcon = defineComponent({
  name: 'ObtainFallbackIcon',
  setup() {
    return () => h('svg', { 'aria-hidden': 'true', viewBox: '0 0 24 24', width: '1em', height: '1em', fill: 'none', stroke: 'currentColor', 'stroke-width': '1.8', 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }, [
      h('path', { d: 'M12 3.5 19 7.5v9l-7 4-7-4v-9Z' }),
      h('path', { d: 'M5 7.5 12 11.5l7-4M12 11.5v9' }),
      h('path', { d: 'M9.5 15.5h5M12 13v5' }),
    ])
  },
})

export const ObtainLinkIcon = defineComponent({
  name: 'ObtainLinkIcon',
  setup() {
    return () => h('svg', { 'aria-hidden': 'true', class: 'ef-item-tooltip-card__chevrons', viewBox: '0 0 24 24', width: '1em', height: '1em', fill: 'none', stroke: 'currentColor', 'stroke-width': '3', 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }, [
      h('path', { d: 'm6 17 5-5-5-5m7 10 5-5-5-5' }),
    ])
  },
})
