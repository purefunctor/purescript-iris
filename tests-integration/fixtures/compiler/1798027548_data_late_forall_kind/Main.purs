module Main where

data Tagged :: Type -> forall k. k -> Type
data Tagged a b = Tagged a

symbol :: Tagged Int "label"
symbol = Tagged 0

constructor :: Tagged Int Array
constructor = Tagged 0

inferred = Tagged 0

inferredRead (Tagged value) = value

checkedRead :: forall a k (b :: k). Tagged a b -> a
checkedRead (Tagged value) = value
