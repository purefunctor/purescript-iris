module Main where

class Value a where
  value :: a

instance Value Int where
  value = 42

class Other a where
  other :: a

instance Other Int where
  other = 1

class Handler a where
  handle :: Value Int => Other Int => a -> Int

data Added = Added

instance Handler Added where
  handle :: Value Boolean => Value Int => Other Int => Added -> Int
  handle _ = if value then value else other

instance Value Boolean where
  value = true

data Reordered = Reordered

instance Handler Reordered where
  handle :: Other Int => Value Int => Reordered -> Int
  handle _ = value

data Omitted = Omitted

instance Handler Omitted where
  handle :: Omitted -> Int
  handle _ = 7

added :: Int
added = handle Added

reordered :: Int
reordered = handle Reordered

omitted :: Int
omitted = handle Omitted
