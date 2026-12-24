module Main where

data Box a = Box a

class Show a where
  show :: a -> String

type T f x = forall b. Show b => x -> f b

value :: T (T Box) Int
value _ x = Box x

shown :: (String -> forall a. a) -> T (T Box) Int
shown crash _ x = Box (crash (show x))
