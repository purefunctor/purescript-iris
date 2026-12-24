module Main where

data Box a = Box a

type T f x = forall b. x -> f b

class Make a where
  make :: T (T Box) a

instance Make Int where
  make _ x = Box x

applied :: Box Int
applied = make 0 "text"
