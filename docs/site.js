const copy = document.querySelector('[data-copy]');
const message = document.getElementById('message');
const label = copy.querySelector('.copy-label');
const labelText = label.textContent;

copy.addEventListener('click', async () => {
  const text = message.innerText.trim();
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const range = document.createRange();
    range.selectNodeContents(message);
    const sel = getSelection();
    sel.removeAllRanges();
    sel.addRange(range);
    document.execCommand('copy');
    sel.removeAllRanges();
  }
  label.textContent = 'Copied';
  setTimeout(() => { label.textContent = labelText; }, 1600);
});
