import { defineComponent, h, type VNode } from 'vue'

function icon(children: VNode[]) {
  return h('svg', {
    viewBox: '0 0 24 24',
    width: '0.8em',
    height: '0.8em',
    fill: 'none',
    stroke: 'currentColor',
    'stroke-width': '1.8',
    'stroke-linecap': 'round',
    'stroke-linejoin': 'round',
    'aria-hidden': 'true',
  }, children)
}

export const ResetViewIcon = defineComponent({
  name: 'ResetViewIcon',
  setup() {
    return () => icon([
      h('path', { d: 'M12 3v3M12 18v3M3 12h3M18 12h3' }),
      h('circle', { cx: '12', cy: '12', r: '4.5' }),
      h('path', { d: 'M12 12h.01' }),
    ])
  },
})

export const BriefingIcon = defineComponent({
  name: 'BriefingIcon',
  setup() {
    return () => icon([
      h('path', { d: 'M6.5 3.5H14l4 4V20a.5.5 0 0 1-.5.5h-11a.5.5 0 0 1-.5-.5V4a.5.5 0 0 1 .5-.5Z' }),
      h('path', { d: 'M14 3.5V8h4M9 12h6M9 15.5h4' }),
    ])
  },
})

export const DataInfoIcon = defineComponent({
  name: 'DataInfoIcon',
  setup() {
    return () => icon([
      h('ellipse', { cx: '12', cy: '6', rx: '6', ry: '2.5' }),
      h('path', { d: 'M6 6v6c0 1.4 2.7 2.5 6 2.5s6-1.1 6-2.5V6' }),
      h('path', { d: 'M6 12v6c0 1.4 2.7 2.5 6 2.5s6-1.1 6-2.5v-6' }),
    ])
  },
})

export const IntelPanelIcon = defineComponent({
  name: 'IntelPanelIcon',
  setup() {
    return () => icon([
      h('rect', { x: '4', y: '4', width: '16', height: '16', rx: '1.5' }),
      h('path', { d: 'M14 4v16M7.5 9h3M7.5 12h3M7.5 15h3' }),
    ])
  },
})

export const ChevronLeft = defineComponent(() => () => icon([h('path', { d: 'M15 4l-8 8 8 8' })]))
export const ChevronRight = defineComponent(() => () => icon([h('path', { d: 'M9 4l8 8-8 8' })]))
export const Plus = defineComponent(() => () => icon([h('path', { d: 'M12 4v16M4 12h16' })]))
export const Minus = defineComponent(() => () => icon([h('path', { d: 'M4 12h16' })]))
export const Crosshair = defineComponent(() => () => icon([h('path', { d: 'M3 8V3h5M16 3h5v5M21 16v5h-5M8 21H3v-5M12 9v6M9 12h6' })]))
export const Close = defineComponent(() => () => icon([h('path', { d: 'M5 5l14 14M19 5L5 19' })]))
