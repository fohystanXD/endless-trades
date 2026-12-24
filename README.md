# Endless Trades

A Pojarush / Horizon server mod. Villagers and wandering traders within 12 blocks of a player get a very high
trade limit (1,000,000 uses per trade), so they never lock. New trades from a level-up get it within a few seconds.

- Prices never go up from using a trade: each trade's demand is set back to zero. Hero of the Village and other reputation prices are left alone.
- The change is saved in the villager. Removing the mod does not undo it for villagers it already touched.
- It runs every 2 seconds, on at most 30 traders at a time.
