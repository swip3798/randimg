# randimg

A _very_ simple webserver that just allows to configure endpoints which randomly returns the content of the configured collection of urls. It only acts as a proxy, it can't host images itself (yet?).

I use this for having a more customized background image for the [TablissNG](https://github.com/BookCatKid/TablissNG) extension.

## Usage

I recommend hosting via docker with docker-compose.

```yml
services:
  randimg:
    image: ghcr.io/swip3798/randimg:latest
    container_name: randimg
    restart: unless-stopped
    ports:
      - "3000:3000"
    volumes:
      - ./config.json5:/etc/randimg/config.json5:ro
```

For the endpoints use the config.json5 file. It uses [json5](https://json5.org/), a more human-friendly version of json.

```json
{
    endpoints: {
        backgrounds: {
            path: "/background",
            urls: [
                "https://example.org/image/1",
                "https://example.org/image/2",
                "https://example.org/image/3",
                "https://example.org/image/4",
            ],
        },
        profilePics: {
            path: "/profile",
            urls: [
                "https://example.org/image/5",
                "https://example.org/image/6",
                "https://example.org/image/7",
            ],
        },
    },
}
```

When now visiting `https://yourdomain.com:3000/background`, a random image (1-4) will be returned.
