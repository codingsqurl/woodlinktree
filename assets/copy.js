// Tap-to-copy for payment handles (Zelle / Apple Pay have no shareable URL).
// Buttons carry data-copy (the value) and data-copied (localized toast text).
(function () {
  var toast = document.querySelector('.toast');
  var timer = null;
  document.querySelectorAll('[data-copy]').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var value = btn.getAttribute('data-copy');
      navigator.clipboard.writeText(value).then(function () {
        if (!toast) return;
        toast.textContent = btn.getAttribute('data-copied') + ' ' + value;
        clearTimeout(timer);
        timer = setTimeout(function () { toast.textContent = ''; }, 2500);
      });
    });
  });
})();
