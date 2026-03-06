(function () {
  var STORAGE_KEY = 'gb-opcode-completed-cells';
  var CODE_PREFIX = 'gbop1:';
  var container = document.getElementById('container');
  var progressInput = document.getElementById('progress-code');
  var applyButton = document.getElementById('apply-progress');
  var copyButton = document.getElementById('copy-progress');
  var state = loadState();

  if (!container || !progressInput || !applyButton || !copyButton) return;

  function loadState() {
    try {
      var raw = window.localStorage.getItem(STORAGE_KEY);
      var parsed = raw ? JSON.parse(raw) : [];
      return new Set(Array.isArray(parsed) ? parsed : []);
    } catch (error) {
      return new Set();
    }
  }

  function saveState() {
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(Array.from(state)));
    } catch (error) {
    }
  }

  function getButtons() {
    return Array.prototype.slice.call(
      container.querySelectorAll('button[aria-label^="Opcode:"]')
    );
  }

  function getButtonFromTarget(target) {
    if (!target || !(target instanceof Element)) return null;
    return target.closest('button[aria-label^="Opcode:"]');
  }

  function getButtonKey(button) {
    var table;
    var caption;

    if (!button) return null;

    table = button.closest('table');
    caption = table ? table.querySelector('caption') : null;

    return [
      caption ? caption.textContent.trim() : 'table',
      button.getAttribute('aria-label') || '',
    ].join(' | ');
  }

  function setMarked(button, marked) {
    var cell = button ? button.closest('td') : null;

    if (!button || !cell) return;

    button.classList.toggle('opcode-completed-button', marked);
    cell.classList.toggle('opcode-completed', marked);
  }

  function syncAllButtons() {
    getButtons().forEach(function (button) {
      var key = getButtonKey(button);
      if (!key) return;
      setMarked(button, state.has(key));
    });
  }

  function toBase64(bytes) {
    var binary = '';

    bytes.forEach(function (byte) {
      binary += String.fromCharCode(byte);
    });

    return window.btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/g, '');
  }

  function fromBase64(value) {
    var normalized = value.replace(/-/g, '+').replace(/_/g, '/');
    var padded = normalized + '==='.slice((normalized.length + 3) % 4);
    var binary = window.atob(padded);
    var bytes = [];
    var index;

    for (index = 0; index < binary.length; index += 1) {
      bytes.push(binary.charCodeAt(index));
    }

    return bytes;
  }

  function exportCode() {
    var buttons = getButtons();
    var bytes = new Uint8Array(Math.ceil(buttons.length / 8));

    buttons.forEach(function (button, index) {
      var key = getButtonKey(button);
      if (!key || !state.has(key)) return;
      bytes[Math.floor(index / 8)] |= 1 << (index % 8);
    });

    return CODE_PREFIX + toBase64(bytes);
  }

  function refreshCodeField() {
    progressInput.value = exportCode();
  }

  function importCode(code) {
    var buttons = getButtons();
    var nextState = new Set();
    var payload = code.trim();
    var bytes;

    if (!payload) {
      state = nextState;
      saveState();
      syncAllButtons();
      refreshCodeField();
      return true;
    }

    if (payload.indexOf(CODE_PREFIX) !== 0) {
      return false;
    }

    try {
      bytes = fromBase64(payload.slice(CODE_PREFIX.length));
    } catch (error) {
      return false;
    }

    buttons.forEach(function (button, index) {
      var key = getButtonKey(button);
      var byte = bytes[Math.floor(index / 8)] || 0;
      var marked = (byte & (1 << (index % 8))) !== 0;

      if (key && marked) {
        nextState.add(key);
      }
    });

    state = nextState;
    saveState();
    syncAllButtons();
    refreshCodeField();
    return true;
  }

  container.addEventListener('contextmenu', function (event) {
    var button = getButtonFromTarget(event.target);
    var key = getButtonKey(button);

    if (!button || !key) return;

    event.preventDefault();

    if (state.has(key)) {
      state.delete(key);
      setMarked(button, false);
    } else {
      state.add(key);
      setMarked(button, true);
    }

    saveState();
    refreshCodeField();
  });

  applyButton.addEventListener('click', function () {
    if (!importCode(progressInput.value)) {
      window.alert('Invalid progress code.');
    }
  });

  copyButton.addEventListener('click', function () {
    refreshCodeField();
    progressInput.select();
    progressInput.setSelectionRange(0, progressInput.value.length);

    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(progressInput.value);
      return;
    }

    document.execCommand('copy');
  });

  function waitForButtons(attempt) {
    if (getButtons().length > 0) {
      syncAllButtons();
      refreshCodeField();
      window.setInterval(function () {
        syncAllButtons();
      }, 500);
      return;
    }

    if (attempt >= 120) return;

    window.setTimeout(function () {
      waitForButtons(attempt + 1);
    }, 100);
  }

  waitForButtons(0);
})();
