# README

## 这是什么
>在线网址可参考如下：  
>[EnglishWiki](https://en.wikipedia.org/wiki/Structured_programming)  
>
>有关书籍则可以参考（仅推荐，不代表本人已经深入理论）：  
>[计算机程序的构造和解释（第二版）-1~3章](https://book.douban.com/subject/1148282/)  
>[计算理论导引（第三版）-1.1](https://book.douban.com/subject/1852515/)

这是我针对于“面向结构的经典编程范式”，即While+IF控制流的共同组合的程序抽象  
它并不是以面向功能/工具/框架为目标的，而是直接对接我对“面向结构”的思考  

我们认为结构式编程的某些固定模式可以通过程序化的形式来直接使用，并且最终通过一个Run函数展开在用户域来表达类似逻辑，从而省去用户手写While+IF的搭配，而这个搭配存在其他的类似语义的表达
- Loop + Enum Match ,then break
- While + Enum Match

WhileMachine实际展开了两层While+If的模式
- Machine层，第一层While，是整个While+IF模式的总计算机器
- Node层，Machine以下的子While，代表Machine的计算步骤之一

我们设想Machine和Node的所有开关逻辑应当由用户承担  
在此之前我们需要解决的核心问题则是Rust对闭包域与Run函数域的隔离  
这个问题实际可以通过一个Channel总线来解决
- 传递一个Sender进入用户逻辑，通过Clone方法获得足够多的Sender  
  我们实际尝试过在Add方法内封装Sender，但是它不能在用户（Main）域中检测到  
  没有一个用户（栈）的所有者映射它，如果尝试映射它则本末倒置了  
  用户仍然需要操作处于用户域的映射体，不如自行创建后传入，并使用  
- 唯一Receiver由Machine所有

解决信号传递问题后，我们就可以在Run函数内置IF结束条件的模拟了
- 传递Node结束信号来结束当前运行闭包的While循环，等效为IF结束条件满足，且用户可以直接感知
- 传递Machine结束信号来结束整个Machine的While循环，结束当前闭包后满足中途退出条件而Break  
  而不是继续线性遍历下一个Node。某些时候，逻辑略微疏忽的While+IF的确会导致错误的进入并导致了错误的额外逻辑行为

实际编写到能够满足这里的能力（甚至有令我意外的，如闭包嵌套WhileMachine的使用），这个程序的确能够满足我的意图，但仍然存在疏忽
- 没有解决用户逻辑如何重新开启关闭的Node，这个问题导致WhileMachine只是一个单程机器
  所以我们引入了Reset的信号传递，让所有的Node存储FunctionName的String来避免直接传输Vec下标的强约束行为
- 没有解决用户逻辑没有发送MachineDone的信息，且所有用户逻辑都被关闭
  这时我们尝试在Machine的结束边界之前设置了BoolPool的检测，确认所有的Node被False也能够让Machine一起False，正常退出机器  
  BoolPool的成立前提是所有Node为False被视为异常状态，这与Reset的成立前提冲突——后者拥有重新设置Node为True的能力

实际这个程序还可能存在其他疏忽，但我一概不知

## 如何使用
有关详细使用情景，请参考仓库内Test.rs文件  
此处展现一个简单的使用例子（同mod.rs所呈现的那样）  
```rust
 use ToyWhile::WhileMachine::Machine::*;
 
 fn main() {     
     let mut WhileMachine = WhileMachine::InitWhileMachine();
 
     let SenderHandle_X = WhileMachine.GetWhileMachineSender();
     let Closure_X = move || {
         let mut InnerClosure_VarX:i32 = 0;
 
         println!("HelloWorld,From X");
         
         while InnerClosure_VarX < 10 {
             InnerClosure_VarX += 1;
             println!("While Do: InnerClosure_VarX++, Now: {}", InnerClosure_VarX);
         }
 
         SenderHandle_X.Send_AllDone();
     };
 
     WhileMachine.WhileTable.AddSingleWhileNode(true, "Closure_X".to_string(), Closure_X);
 
     WhileMachine.RunWhileMachine(); 
}
```

# EMDAER

## 这不是什么
参考如下列表
- Scheduler，或更重的任务调度器
- X应用，它不能直接搭建可用的应用，因为它不是应用层为基础的程序

## 这不能怎么使用
参考如下列表  

此处是硬禁用，保证逻辑出错
- 不能将WhileMachine在多线程使用情境中，从X线程传递至Y线程  
  理由：WhileMachine自动实现（内部使用Rc容器，不是Arc），!Send和!Sync

此处曾是硬禁用，但我们解决了
- ~~闭包内多次（存在第二次或以上）调用信号发送方法，哪怕方法不同~~  
  已解决：现在通过Buffer存储冗余信号，采用“最后发送胜利”仲裁。此处保留决策理由  
  我们所使用的Channel是std::sync::mpsc内的，Channel给出的Recv方法存在如下分歧
  - recv()，这一方法会导致方法调用的第一次时在Run域内卡死，因为Sender数量不小于1但这些Sender无法被销毁
  一旦使用该函数进行recv()，它没有任何办法结束——RecvError没有线程提供
  - recv_timeout()，这可以是一个解决方法且提供Config，这相当于设置一个活跃时间并将活跃时间以外的传递视为无效  
  但我们无法提供一个充分的活跃时间来保证所有信号的接收  
  - 最后，我们只能选择try_recv()  
  Run函数只检测最后一次信号，我预测如果多次发送信号，可能是“最先发送者胜”的仲裁机制，检测信号只在Run函数只有一次  
  ~~或者就是个错误，因为你可能因为多次Send()导致了历史信号残留~~  

此处是软禁用，我们不能保证这些逻辑是否应该归属于错误，但你可能需要关心一下它们的“意外”
- 给多个Node命名同样的名字，这可能不是错误，但逻辑会把这个同名的所有Node都进行Reset

## 这不应该实现什么
参考如下列表
- 内部实现并行化
  - 现有项目足够通用，应当保持精简
  - 单线程情景性能浪费
  - 并行化不属于设计意图所包含的
  - 用户可以协调并行编程，而只需要知道这是一个单线程,不可向其他线程传递的程序
  - 并行化导致了项目内部实现的复杂化，刻意在实现意图外保持精简是一种美德，参考“KISS”原则
  - 并行化除了导致项目内部的复杂化，还导致了用户的输入同步复杂化