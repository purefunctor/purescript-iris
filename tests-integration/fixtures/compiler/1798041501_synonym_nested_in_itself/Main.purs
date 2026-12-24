module Main where

data Box a = Box a

type T f x = forall b. x -> f b

value :: T (T Box) Int
value _ x = Box x

number :: Box Int
number = value 0 "text"

first :: T (T (T Box)) Int
first _ x _ = Box x

second :: T (T (T Box)) Int
second _ _ x = Box x
