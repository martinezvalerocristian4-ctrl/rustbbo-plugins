# Look organizer

A window to change your look, like the one of the client, with your clothes in order.

| | |
|---|---|
| `:clothes`, `:ropa`, or its icon in the bottom bar | opens it |
| The bar over the clothes | shows only the starred, the ordinary, the HC, the claimed, the rare and limited, or the NFT ones |
| The star of a garment | keeps it with your favourites |
| The magnifier | looks for a garment by its name |
| The box beside it | shows also the clothes you do not have, to try them on |
| The edge under the clothes | makes the window taller, with more rows |

- Under the avatar it says the name and the kind of what you wear in that part.
- It has the featured looks, your effects and your NFT looks too, and the effect is seen on the avatar.
- When you change to a garment without colours and back, your colours come back.
- Nothing changes in the hotel until you press Save changes.
- The hotel tells the claimed clothes only when you enter. If you install it inside of the hotel, an alert asks you to enter again, once.
- Clothes you do not have can only be tried on. The button to save is off while you wear one.

## Where its data comes from

- **The kind of a garment.** `data/hats.txt` has, for each garment that is sold, its number, its kind and the code of its furni.
  It comes from the public list of furni of Habbo. Once a day the plugin asks for a newer one, only text, to
  [habbo-clothes-list](https://github.com/martinezvalerocristian4-ctrl/habbo-clothes-list), where a GitHub Action writes it every
  night. Without an answer it goes on with the last one it had.
- **Where the avatar stands.** `data/boxes.bin` has the box of each garment in its eight directions, measured from the clothes of
  Habbo. It only centres the avatar. A garment that is not there is worn just the same.
- **The small looks** are asked to the imaging of Habbo, with the look and nothing else.

The pictures of the tabs, the hat of the icon and the marks of HC, rare, limited and NFT come from the Habbo client. The rest was
made for this plugin.
