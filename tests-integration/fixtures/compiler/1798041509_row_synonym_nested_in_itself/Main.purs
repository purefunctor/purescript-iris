module Main where

data Box a = Box a

data RowBox :: Row Type -> Type
data RowBox r = RowBox (Record r)

type T f x = forall b. { value :: x, next :: b } -> f b
type R f r = forall t. { | r } -> f t

previous :: T (T Box) Int
previous _ { value } = Box value

next :: T (T Box) Int
next _ { next } = Box next

row :: R (R RowBox) ()
row _ x = RowBox x
