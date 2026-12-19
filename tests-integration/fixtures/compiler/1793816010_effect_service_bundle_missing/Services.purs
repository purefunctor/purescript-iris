module Services where

import Prelude

import Iris.Effect (class Has, Environment, getService, type (&))

newtype First = First Int

newtype Second = Second Int

type Shop = First & Second

reading :: forall services. Has Shop services => Environment services -> Int
reading services = case getService services, getService services of
  First first, Second second -> first * 100 + second

inferred services = reading services

type Repeated = Second & Second

repeated :: forall r. Has Repeated r => Environment r -> Second
repeated = getService
