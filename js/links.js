// links.js — tap-to-copy for payment handles with no shareable URL (Zelle,
// Apple Pay). Same behavior as the main site's link-list.tsx: degrades to an
// inert button if the Clipboard API is unavailable. The page works with zero
// JS — this only powers buttons carrying a data-copy attribute.
document.addEventListener('click', function (e) {
  var btn = e.target.closest('button[data-copy]')
  if (!btn) return
  var val = btn.getAttribute('data-copy') || ''
  if (!navigator.clipboard || !val) return
  navigator.clipboard.writeText(val).then(function () {
    var sub = btn.querySelector('.link-sub')
    if (!sub || btn.dataset.busy) return
    btn.dataset.busy = '1'
    var prev = sub.textContent
    sub.textContent = (btn.getAttribute('data-copied') || 'Copied') + ' ' + val
    setTimeout(function () {
      sub.textContent = prev
      delete btn.dataset.busy
    }, 1600)
  })
})
