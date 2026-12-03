import '@fontsource-variable/instrument-sans/wght.css';
import '@fontsource-variable/newsreader/wght.css';
import './app.css';

const locale = document.documentElement.lang || 'en';

for (const form of document.querySelectorAll('form[data-confirm]')) {
    form.addEventListener('submit', event => {
        if (!window.confirm(form.dataset.confirm)) event.preventDefault();
    });
}
document.querySelector('[data-validation-summary]')?.focus();

for (const menu of document.querySelectorAll('details.language')) {
    document.addEventListener('click', event => {
        if (!menu.contains(event.target)) menu.open = false;
    });
    menu.addEventListener('keydown', event => {
        if (event.key === 'Escape' && menu.open) {
            menu.open = false;
            menu.querySelector('summary').focus();
        }
    });
}

const shortDate = new Intl.DateTimeFormat(locale, { dateStyle: 'medium' });
const dateTime = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
const relative = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });
for (const time of document.querySelectorAll('time[data-format-date], time[data-format-datetime], time[data-relative-date]')) {
    const date = new Date(time.dateTime.replace(' ', 'T'));
    if (Number.isNaN(date.getTime())) continue;
    if ('formatDate' in time.dataset) time.textContent = shortDate.format(date);
    if ('formatDatetime' in time.dataset) time.textContent = dateTime.format(date);
    if ('relativeDate' in time.dataset) {
        time.title = dateTime.format(date);
        const seconds = (date.getTime() - Date.now()) / 1000;
        const units = [['year', 31_536_000], ['month', 2_592_000], ['day', 86_400], ['hour', 3600], ['minute', 60], ['second', 1]];
        const [unit, scale] = units.find(([, size]) => Math.abs(seconds) >= size) ?? units.at(-1);
        time.textContent = relative.format(Math.round(seconds / scale), unit);
    }
}
