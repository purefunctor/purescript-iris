module Main where

const :: forall a b. a -> b -> a
const a _ = a

data Item = Item
data Other = Other

class Size a where
  size :: a -> Int

class Size a <= Walk a where
  walk :: a -> Int

instance Size Item where
  size _ = 1

instance Walk Item where
  walk = const (\_ -> 1) (walk Other)

instance Size Other where
  size _ = 1

instance Walk Other where
  walk :: Walk Item => Other -> Int
  walk = const (\_ -> 1) (size Item)
