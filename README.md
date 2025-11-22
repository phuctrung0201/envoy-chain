# Envoy Block Chain

This project is to implement an envoy control plane in Rust. 
The control plane will be decentralized by building 
a block chain which contains gateway configuration.

The chain allow configuration be stored without a central datastore. 
When new node appears, they load the configuration form the chain. 

Therefore, the chain prevent the gateway cluster from single points of failures.
