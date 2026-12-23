module Class where

class K a b x where
  k :: a -> b -> x -> Int

class D a x | a -> x where
  d :: a -> x

instance D String Int where
  d _ = 0
