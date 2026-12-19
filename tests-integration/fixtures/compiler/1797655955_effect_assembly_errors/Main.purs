module Main where

import Prelude

import Iris.Effect (class Has, type (&))
import Iris.Effect.Assembly ((&))
import Iris.Effect.Assembly as Assembly
import Iris.Effect.Eff (Eff)

newtype Pool = Pool String

newtype Users = Users String

newtype Orders = Orders String

newtype Report = Report String

users :: forall services. Has Pool services => Eff services String Users
users = Users <$> pure "users"

orders :: forall services. Has Pool services => Eff services String Orders
orders = Orders <$> pure "orders"

report :: forall services. Has (Users & Orders) services => Eff services String Report
report = Report <$> pure "report"

misordered = Assembly.closed Assembly.do
  Assembly.provide (Pool "primary")
  Assembly.parallel (orders & report & users)

missing = Assembly.closed Assembly.do
  Assembly.parallel (orders & users)

provided = Assembly.closed Assembly.do
  Assembly.provide (Pool "primary")
  Assembly.provide (Pool "replica")

repeated = Assembly.closed Assembly.do
  Assembly.provide (Pool "primary")
  Assembly.parallel (users & users)

notConstructor = Assembly.closed Assembly.do
  Assembly.provide (Pool "primary")
  Assembly.parallel (Orders "orders" & users)

unnamed = Assembly.closed Assembly.do
  Assembly.provide { name: "pool" }
