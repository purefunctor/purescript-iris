module Library where

data Box a = Box a

type T f x = forall b. x -> f b

make :: (forall a. a) -> T (T Box) Int
make x _ _ = Box x
