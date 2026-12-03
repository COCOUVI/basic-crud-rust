import 'tom-select/dist/css/tom-select.css';
import 'trix/dist/trix.css';
import TomSelect from 'tom-select';
import Trix from 'trix';

const toolbarLabels = document.querySelector('#editor-toolbar-labels');
const contentField = document.querySelector('#content');

if (contentField && toolbarLabels) {
    for (const label of toolbarLabels.content.querySelectorAll('[data-trix-key]')) {
        Trix.config.lang[label.dataset.trixKey] = label.textContent;
    }

    const editor = document.createElement('trix-editor');
    const hidden = document.createElement('input');
    hidden.type = 'hidden';
    hidden.id = 'trix-value';
    hidden.name = contentField.name;
    hidden.value = contentField.value;
    editor.id = 'rich-content';
    editor.setAttribute('input', hidden.id);
    editor.setAttribute('aria-labelledby', 'content-label');
    for (const attribute of ['aria-invalid', 'aria-describedby']) {
        if (contentField.hasAttribute(attribute)) {
            editor.setAttribute(attribute, contentField.getAttribute(attribute));
        }
    }
    editor.addEventListener('trix-file-accept', event => event.preventDefault());
    editor.addEventListener('trix-initialize', () => {
        editor.toolbarElement.querySelector('[data-trix-action="attachFiles"]')?.remove();
    });

    const container = document.createElement('div');
    container.className = 'editor-wrapper';
    container.append(hidden, editor);
    contentField.replaceWith(container);
    document.querySelector('#content-label').htmlFor = editor.id;
}

const title = document.querySelector('#title');
const slug = document.querySelector('#slug');
if (title && slug) {
    let customSlug = slug.value.length > 0;
    slug.addEventListener('input', () => { customSlug = slug.value.length > 0; });
    title.addEventListener('input', () => {
        if (customSlug) return;
        slug.value = title.value.toLowerCase()
            .normalize('NFKD').replace(/\p{Mark}/gu, '')
            .trim().replace(/\s+/g, '-').replace(/[^a-z0-9_-]+/g, '').replace(/-{2,}/g, '-')
            .replace(/^-+|-+$/g, '').slice(0, 120);
    });
}

const tags = document.querySelector('#tags');
if (tags) {
    new TomSelect(tags, {
        maxItems: 3,
        persist: false,
        createFilter: value => Array.from(value.trim()).length <= 20,
        create: input => ({ text: input.trim(), value: input.trim() }),
        render: {
            no_results: () => document.createElement('span'),
            option_create: (data) => {
                const option = document.createElement('div');
                option.className = 'create';
                option.textContent = data.input;
                return option;
            },
        },
    });
}

const image = document.querySelector('#image');
const preview = document.querySelector('[data-image-preview]');
const imageUrl = document.querySelector('#image_url');
if (image && preview && imageUrl) {
    const current = preview.getAttribute('src');
    let blobUrl;
    image.addEventListener('change', () => {
        if (blobUrl) URL.revokeObjectURL(blobUrl);
        blobUrl = image.files[0] ? URL.createObjectURL(image.files[0]) : undefined;
        if (blobUrl) imageUrl.value = '';
        if (blobUrl || current) preview.src = blobUrl || current;
        else preview.removeAttribute('src');
        preview.hidden = !(blobUrl || current);
    });
    imageUrl.addEventListener('input', () => {
        if (!image.files.length) return;
        image.value = '';
        image.dispatchEvent(new Event('change'));
    });
    preview.addEventListener('error', () => { preview.hidden = true; });
}
