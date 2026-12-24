module Main where

data Box a = Box a

type T f x = forall b. x -> f b
type U x = T (T Box) x
type V f x = T f x

through :: U Int
through _ x = Box x

mixed :: T (V Box) Int
mixed _ x = Box x

applied :: U Int -> Box Int
applied f = f 0 "text"
