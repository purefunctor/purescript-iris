module Main where

type Labelled = (x :: Int)

class Determined a (r :: Row Type) | a -> r
class Determiner (r :: Row Type) a | r -> a

instance Determined Int Labelled
instance Determiner Labelled Int
