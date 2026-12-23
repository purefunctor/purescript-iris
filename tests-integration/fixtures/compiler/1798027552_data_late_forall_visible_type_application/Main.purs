module Main where

data Tagged :: Type -> forall k. k -> Type
data Tagged a b = Tagged a

first = Tagged @Int

both :: Tagged Int "label"
both = Tagged @Int @"label" 0

second :: Tagged Int Array
second = Tagged @_ @Array 0
