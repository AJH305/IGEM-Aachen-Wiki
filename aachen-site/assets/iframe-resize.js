window.addEventListener('message', function (e) {
    if (e.origin === 'https://teams.igem.org') {
        const {type, data} = JSON.parse(e.data);
        if (type === 'igem-attribution-form') {
            document.getElementById('igem-attribution-form').style.height = `${data + 100}px`;
        }
    }
});
