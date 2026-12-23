module Main where

data Rose :: Type -> forall k. k -> Type
data Rose a b = Rose a (Forest a)

data Forest a = Forest (Trees a)

type Trees a = Array (Rose a "tree")

rose :: Rose Int Array
rose = Rose 0 (Forest [Rose 1 (Forest [])])

forest :: forall a k (b :: k). Rose a b -> Trees a
forest (Rose _ (Forest trees)) = trees
