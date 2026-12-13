import { defineComponent, h } from 'vue'

export const AlertTickIcon = defineComponent({
  name: 'AlertTickIcon',
  setup() {
    return () => h('svg', { viewBox: '0 0 24 24', fill: 'none', width: '0.8em', height: '0.8em', 'aria-hidden': 'true' }, [
      h('path', { d: 'M4.89163 13.2687L9.16582 17.5427L18.7085 8', stroke: 'currentColor', 'stroke-width': '3', 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }),
    ])
  },
})

export const AlertCloseIcon = defineComponent({
  name: 'AlertCloseIcon',
  setup() {
    return () => h('svg', { viewBox: '0 0 24 24', width: '0.8em', height: '0.8em', fill: 'none', stroke: 'currentColor', 'stroke-width': '2.2', 'stroke-linecap': 'round', 'aria-hidden': 'true' }, [
      h('path', { d: 'M4 4l16 16M20 4L4 20' }),
    ])
  },
})
