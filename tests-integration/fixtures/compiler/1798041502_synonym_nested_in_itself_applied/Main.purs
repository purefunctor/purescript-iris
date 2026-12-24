module Main where

data Box a = Box a

type T f x = forall b. x -> f b

two :: T (T Box) Int -> Box Boolean
two f = f 0 "text"

three :: T (T (T Box)) Int -> Box Boolean
three f = f 0 "text" 'c'

partial :: T (T (T Box)) Int -> T Box String
partial f = f 0 1

expanded :: T (T Box) Int -> (forall b. Int -> (forall c. b -> Box c))
expanded f = f

polymorphic :: forall f x y. T (T f) x -> x -> y -> f Boolean
polymorphic f x y = f x y

specialised :: T (T Box) Int -> Box Boolean
specialised f = polymorphic f 0 "text"
