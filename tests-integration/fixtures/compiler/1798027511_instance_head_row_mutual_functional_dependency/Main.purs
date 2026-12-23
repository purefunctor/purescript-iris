module Main where

type Labelled = (x :: Int)

class Mutual a (r :: Row Type) | a -> r, r -> a
class Outside a b (r :: Row Type) | a -> b, b -> a, a -> r
class Itself (r :: Row Type) | r -> r

instance Mutual Int Labelled
instance Mutual String (y :: Int)
instance Outside Int Int Labelled
instance Itself Labelled
