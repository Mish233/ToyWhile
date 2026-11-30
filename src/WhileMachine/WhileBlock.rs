use std::sync::mpsc::{self, Sender, Receiver};
use std::cell::RefCell;
use std::vec::Vec;
use std::rc::Rc;

///WhileMachine的总概念抽象
pub struct WhileMachine 
{
    MachineTrigger: bool,
    //WhileTable: Vec<WhileNode>,
    pub WhileTable: WhileTable,
    WhileMachineChannel: WhileMachineChannel,
}

pub struct WhileTable 
{
    InnerVecTable: Vec<WhileNode>,
}
///WhileMachine的While块抽象，用户闭包的最小存储单位
pub struct WhileNode
{
    Trigger: bool,
    NodeClosures: WhileFunction,
}

pub struct WhileFunction
{
    FunctionName: String,
    ClosuresStatus: WhileStatus,
    NodeClosures: Box<dyn FnMut()>,
}

///Machine中对Closure域和Machine域进行信号传递的Channel  
/// - WhileMachineSender，封装Sender，提供内部方法操作信号内存  
///   - Closure域，经过clone所得，在Add方法中自动封装  
///   - Machine域，克隆至CLosure域的母本，当且仅当Machine判定为异常时根据机制使用  
/// - Receiver，Machine域中“只读”。我们使用的是mpsc库的channel，所以有且只有一个  
struct WhileMachineChannel {
    Sender: Rc<RefCell<WhileMachineSender<ChannelSignal>>>,
    Receiver: Rc<RefCell<Receiver<ChannelSignal>>>,
}

///对WhileMachineChannel内的Sender的封装  
#[derive(Clone)]
pub struct WhileMachineSender<ChannelSignal> {
    //TODO：封装自身内部的ChannelSignal
    InnerSender: Sender<ChannelSignal>,
}

///对WhileMachine中的两个信号的总封装  
/// - NodeSignal，即Enum的“WhileStatus”，代表节点的开关信号  
/// - MachineSignal，即Enum“MachineStatus”，代表整个WhileMachine的开关  
#[derive(Clone)]
pub struct ChannelSignal {
    WhileNodeSignal: WhileStatus,
    WhileMachineSignal: MachineStatus,
}

#[derive(Clone)]
pub enum WhileStatus {
    NodeFinish,
    NodeUnFinish,
}

#[derive(Clone)]
pub enum MachineStatus {
    MachineFinish,
    MachineUnFinish,
}

impl WhileMachine {

    /// 初始化WhileMachine的Struct内部要素  
    /// - Trigger：True
    /// - Table：Null
    /// - Channel
    ///   - Sender：WhileMachineSender
    ///   - Receiver：std::mpsc::Receiver
    pub fn InitWhileMachine() -> WhileMachine
    {
        let (Sender, Receiver) = mpsc::channel::<ChannelSignal>();

        // let GlobalSignal: ChannelSignal = ChannelSignal {
        //     WhileNodeSignal: WhileStatus::NodeUnFinish,
        //     WhileMachineSignal: MachineStatus::MachineUnFinish,
        // };

        let WhileMachineSender: WhileMachineSender<ChannelSignal> = WhileMachineSender::<ChannelSignal> {
            InnerSender: Sender,
        };

        WhileMachine {
            MachineTrigger: true,
            WhileTable: WhileTable::InitUnit(),
            WhileMachineChannel: WhileMachineChannel {
                Sender: Rc::new(RefCell::new(WhileMachineSender)),
                Receiver: Rc::new(RefCell::new(Receiver)),
            },
        }

    }

    ///根据WhileTable内存储的WhileNode，线性运行所有的Node  
    ///其流程遵循下述步骤
    /// - 进入WhileMachine由MachineTrigger控制的While循环  
    /// - For遍寻WhileTable  
    /// - 进入WhileNode由Trigger控制的While循环  
    ///   WhileNode的While循环尝试运行用户闭包  
    /// - 所有的Trigger（MachineTrigger和NodeTrigger）完全由用户闭包控制
    ///   除非进入我们假设的“异常情景”  
    ///   - Node域“无法结束”，当NodeTrigger循环次数超过DeadLockNum触发  
    pub fn RunWhileMachine(&mut self) 
    {
        //let MachineTrigger:bool = true;
        //let (Sender, Receiver) = mpsc::channel::<WhileStatus>();
        let mut GlobalSignal = Err(std::sync::mpsc::TryRecvError::Empty);

        while self.MachineTrigger == true {
            //WhimeMachine域

            for CurrentNode in &mut self.WhileTable.InnerVecTable {
                //线性展开WhileTable存储的闭包

                while CurrentNode.Trigger == true {
                    //WhileNode域

                    (CurrentNode.NodeClosures.NodeClosures)();

                    GlobalSignal = self
                        .WhileMachineChannel
                        .Receiver
                        .borrow()
                        .try_recv();

                    let NodeStatus = GlobalSignal.clone().map(|GlobalSignal| GlobalSignal.WhileNodeSignal);

                    // let NodeStatus = self
                    //     .WhileMachineChannel
                    //     .Receiver
                    //     .borrow()
                    //     .try_recv()
                    //     .map(|GlobalSignal| GlobalSignal.WhileNodeSignal);
                    
                    match NodeStatus {
                        Ok(WhileStatus::NodeUnFinish) | Err(_) => {
                            //节点未结束运行
                            CurrentNode.TurnOn();
                        }
                        Ok(WhileStatus::NodeFinish) => {
                            //节点结束运行
                            CurrentNode.TurnOff();
                        }
                    };

                };//WhileNode_X生命结束

                let WhileMachineStatus = GlobalSignal.clone().map(|GlobalSignal| GlobalSignal.WhileMachineSignal);

                // let WhileMachineStatus = self
                //     .WhileMachineChannel
                //     .Receiver
                //     .borrow()
                //     .try_recv()
                //     .map(|GlobalSignal| GlobalSignal.WhileMachineSignal);

                match WhileMachineStatus {
                    Ok(MachineStatus::MachineUnFinish) | Err(_) => {
                        self.MachineTrigger = true;
                    }
                    Ok(MachineStatus::MachineFinish) => {
                        self.MachineTrigger = false;
                        break;
                    }
                };

            };//Table遍寻至末尾的WhileNode

        }; //WhileMachine生命结束

    }

    // pub fn AddSingleWhileNode<F>(&mut self, Trigger: bool, FunctionName: String, mut NodeClosures: F)
    // where
    //     F: FnMut() + 'static,
    // {
    //     //在用户闭包之前，克隆一份WhileMachine域内的Sender，使得用户能够跨域传递Signal
    //     //- 调用.clone方法获取同样向WhileMachine域的Receiver传递信息的Sender
    //     //- 封装Wraped闭包，通过move关键字改变CloneSender所有权，使其可被用户闭包使用

    //     // let CloneSender = self.WhileMachineChannel.Sender.clone();
    //     // let WrapedClosures = Box::new(move || {
    //     //     // Type:WhileMachileSender
    //     //     let Sender = CloneSender.borrow();

    //     //     NodeClosures();

    //     // });

    //     let Node: WhileNode = WhileNode {
    //         Trigger: true,
    //         NodeClosures: WhileFunction {
    //             FunctionName,
    //             ClosuresStatus: WhileStatus::NodeUnFinish,
    //             NodeClosures: Box::new(NodeClosures),
    //         },
    //     };

    //     self.WhileTable.push(Node);

    // }

    // fn ReplaceWhileNodeVec(&mut self, WhileNodeVector: Vec<WhileNode>) 
    // {

    // }

    // pub fn RemoveWhileNode(&mut self, Index: usize) 
    // {
    //     if Index <= self.WhileTable.len() {
    //         self.WhileTable.remove(Index);
    //     } else {
    //         self.WhileTable.remove(self.WhileTable.len());
    //     }
        
    // }

    pub fn GetWhileMachineSender(&mut self) -> WhileMachineSender<ChannelSignal>{
        let CloneSender = self.WhileMachineChannel.Sender.clone();

        CloneSender.borrow().clone()
    }

    fn EndMachineTrigger(&mut self) {
        self.MachineTrigger = false
    }

    fn RestartMachineTrigger(&mut self) {
        self.MachineTrigger = true
    }

}
impl WhileTable {
    fn InitWhileTable() -> WhileTable{
        WhileTable {
            InnerVecTable:vec![],
        }
    }

    pub fn AddSingleWhileNode<F>(&mut self, Trigger: bool, FunctionName: String, mut NodeClosures: F)
    where
        F: FnMut() + 'static,
    {
        //在用户闭包之前，克隆一份WhileMachine域内的Sender，使得用户能够跨域传递Signal
        //- 调用.clone方法获取同样向WhileMachine域的Receiver传递信息的Sender
        //- 封装Wraped闭包，通过move关键字改变CloneSender所有权，使其可被用户闭包使用

        // let CloneSender = self.WhileMachineChannel.Sender.clone();
        // let WrapedClosures = Box::new(move || {
        //     // Type:WhileMachileSender
        //     let Sender = CloneSender.borrow();

        //     NodeClosures();

        // });

        let Node: WhileNode = WhileNode {
            Trigger: true,
            NodeClosures: WhileFunction {
                FunctionName,
                ClosuresStatus: WhileStatus::NodeUnFinish,
                NodeClosures: Box::new(NodeClosures),
            },
        };

        self.InnerVecTable.push(Node);

    }

    pub fn RemoveWhileNode(&mut self, Index: usize) 
    {
        if Index <= self.InnerVecTable.len() {
            self.InnerVecTable.remove(Index);
        } else {
            self.InnerVecTable.remove(self.InnerVecTable.len());
        }
        
    }
}

impl WhileNode {
    fn TurnOn(&mut self) {
        self.Trigger = true;
    }

    fn TurnOff(&mut self) {
        self.Trigger = false;
    }

    fn Rename(&mut self, FunctionName: String) {
        self.NodeClosures.FunctionName = FunctionName;
    }
}

impl WhileMachineSender<ChannelSignal> {

    ///向WhileMachine域发送信号  
    /// - Node：Done
    /// - Machine：Done
    pub fn Send_AllDone(&self) 
    {
        let GlobalSignal: ChannelSignal = ChannelSignal {
            WhileNodeSignal: WhileStatus::NodeFinish,
            WhileMachineSignal: MachineStatus::MachineFinish,
        };

        self.InnerSender.send(GlobalSignal);
    }

    ///向WhileMachine域发送信号  
    /// - Node：Done
    /// - Machine：NotDone
    pub fn Send_NodeDone(&self) 
    {
        let GlobalSignal: ChannelSignal = ChannelSignal {
            WhileNodeSignal: WhileStatus::NodeFinish,
            WhileMachineSignal: MachineStatus::MachineUnFinish,
        };

        self.InnerSender.send(GlobalSignal);
    }

    ///向WhileMachine域发送信号  
    /// - Node：NotDone
    /// - Machine：NotDone
    pub fn Send_NotDone(&self) 
    {
        //别意：向WhileMachine发送存活信号，防止Machine视为异常
        let GlobalSignal: ChannelSignal = ChannelSignal {
            WhileNodeSignal: WhileStatus::NodeUnFinish,
            WhileMachineSignal: MachineStatus::MachineUnFinish,
        };

        self.InnerSender.send(GlobalSignal);
    }

    ///向WhileMachine域发送信号
    /// - Node: NotDone
    /// - Machine: Done
    fn Send_OnlyMachineDone(&self) 
    {
        let GlobalSignal: ChannelSignal = ChannelSignal {
            WhileNodeSignal: WhileStatus::NodeUnFinish,
            WhileMachineSignal: MachineStatus::MachineFinish,
        };

        self.InnerSender.send(GlobalSignal);
    }
}

pub trait WhileMachineUnit {
    fn InitUnit() -> Self;
}

impl WhileMachineUnit for WhileMachine {
    fn InitUnit() -> WhileMachine {
        WhileMachine::InitWhileMachine()
    }
}

impl WhileMachineUnit for WhileTable {
    fn InitUnit() -> WhileTable {
        WhileTable::InitWhileTable()
    }
}