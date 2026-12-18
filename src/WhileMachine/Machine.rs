use std::sync::mpsc::{self, Sender, Receiver};
use std::cell::RefCell;
use std::vec::Vec;
use std::rc::Rc;
use std::option::Option;

///WhileMachine的总概念抽象
pub struct WhileMachine 
{
    pub WhileTable: WhileTable,

    MachineTrigger: bool, 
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

struct WhileFunction
{
    FunctionName: String,
    
    NodeClosures: Box<dyn FnMut()>,

    //临时移除：在实现内未被使用

    //ClosuresStatus: WhileStatus,
}

///Machine中对Closure域和Machine域进行信号传递的Channel  
/// - WhileMachineSender，封装Sender，提供内部方法操作信号内存  
///   - Closure域，经过clone所得，在Add方法中自动封装  
///   - Machine域，克隆至CLosure域的母本，当且仅当Machine判定为异常时根据机制使用  
/// - Receiver，Machine域中“只读”。我们使用的是mpsc库的channel，所以有且只有一个  
struct WhileMachineChannel {
    Sender: Rc<RefCell<WhileMachineSender<ChannelSignal>>>,
    Receiver: Rc<RefCell<WhileMachineReceiver<ChannelSignal>>>,
}

///对WhileMachineChannel内的Sender的封装  
#[derive(Clone)]
pub struct WhileMachineSender<ChannelSignal> {
    InnerSender: Sender<ChannelSignal>,
}

struct WhileMachineReceiver<ChannelSignal> {
    ReceiverBuffer: Vec<ChannelSignal>,
    InnerReceiver: Receiver<ChannelSignal>,
}

///对WhileMachine中的两个信号的总封装  
/// - NodeSignal，即Enum的“WhileStatus”，代表节点的开关信号  
/// - MachineSignal，即Enum“MachineStatus”，代表整个WhileMachine的开关  
#[derive(Clone)]
pub struct ChannelSignal {
    ResetSignal: ResetNodeTrigger,
    WhileNodeSignal: WhileStatus,
    WhileMachineSignal: MachineStatus,
}

///WhileStatus代表了WhileMachine中的WhileNode开关情况  
///最终，它会在RunWhileMachine中被取出，做出置CurrentNode.Trigger的决策  
#[derive(Clone)]
pub enum WhileStatus {
    NodeFinish,
    NodeUnFinish,
}

///MachineStatus代表了WhileMachine中的WhileMachine开关情况  
///它会在每一个Node结束运行时被检测，以决定是否中途退出/末尾退出（保证最后的Node是执行AllDone()）  
#[derive(Clone)]
pub enum MachineStatus {
    MachineFinish,
    MachineUnFinish,
}

///这个枚举名字很怪，我们可能需要重新思考它的命名  
///ResetNodeTrigger是一种向Machine域传递FunctionName的信号  
///Rust的枚举机制允许用户声明无内存占用的枚举类型，这很好  
///所以在需要时，你也可以声明这个枚举有数据内存  
#[derive(Clone)]
pub enum ResetNodeTrigger {
    Reset(String),
    None,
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
        let ReceiverBuffer: Vec<ChannelSignal> = vec![];

        let WhileMachineSender: WhileMachineSender<ChannelSignal> = WhileMachineSender::<ChannelSignal> {
            InnerSender: Sender,
        };

        let WhileMachineReceiver: WhileMachineReceiver<ChannelSignal> = WhileMachineReceiver {
            ReceiverBuffer: ReceiverBuffer,
            InnerReceiver: Receiver,
        };

        WhileMachine {
            MachineTrigger: true,
            WhileTable: WhileTable::InitUnit(),
            WhileMachineChannel: WhileMachineChannel {
                Sender: Rc::new(RefCell::new(WhileMachineSender)),
                Receiver: Rc::new(RefCell::new(WhileMachineReceiver)),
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
    ///   除非进入我们所假设的路径  
    ///   - BoolPool，用户没有使用Reset情况，会将Machine的所有Node置False视为异常状态
    ///     它会检测Machine运行（中途）过的所有Node的Trigger，如果全为False会设置MachineTrigger为False
    ///   - Reset，用户使用了Reset声明一部分节点需要重启
    pub fn RunWhileMachine(&mut self) 
    {
        // let mut GlobalSignal = Err(std::sync::mpsc::TryRecvError::Empty);
        let mut GlobalSignal: ChannelSignal = ChannelSignal {
            ResetSignal: ResetNodeTrigger::None,

            WhileNodeSignal: WhileStatus::NodeFinish,
            WhileMachineSignal: MachineStatus::MachineFinish,
        };

        while self.MachineTrigger == true 
        {
            //WhileMachine域
            let mut BoolPool: Vec<bool> = vec![];
            let mut ResetNodeNamePool: Vec<String> = vec![];

            //线性展开WhileTable存储的闭包
            for CurrentNode in &mut self.WhileTable.InnerVecTable 
            {

                while CurrentNode.Trigger == true 
                {
                    //WhileNode域

                    (CurrentNode.NodeClosures.NodeClosures)();

                    //recv()实际假设Sender会多次发送信息，除非用户主动关闭Channel
                    //在本实现内，这没有任何意义，我们只检查一次信号（这暂时是一个限制）
                    //如果发送失败，它应该被视为失败，不是等待
                    
                    // GlobalSignal = self
                    //     .WhileMachineChannel
                    //     .Receiver
                    //     .borrow()
                    //     .try_recv();

                    GlobalSignal = self
                        .WhileMachineChannel
                        .Receiver
                        .borrow_mut()
                        .Receive_Last();

                    // let NodeStatus = GlobalSignal.clone().map(|GlobalSignal| GlobalSignal.WhileNodeSignal);
                    let NodeStatus = GlobalSignal.WhileNodeSignal.clone();
                    match NodeStatus {
                        WhileStatus::NodeUnFinish => {
                            //节点未结束运行
                            CurrentNode.TurnOn();
                        }
                        WhileStatus::NodeFinish => {
                            //节点结束运行
                            CurrentNode.TurnOff();
                        }
                    };

                    // let ResetNode = GlobalSignal.clone().map(|GlobalSignal| GlobalSignal.ResetSignal);

                    let ResetNode = GlobalSignal.ResetSignal.clone();
                    match ResetNode {
                        ResetNodeTrigger::None => {
                            //Do Nothing
                        }
                        ResetNodeTrigger::Reset(ResetNodeFunctionName) => {
                            ResetNodeNamePool.push(ResetNodeFunctionName);
                        }
                    }

                };//WhileNode_X生命结束

                // let WhileMachineStatus = GlobalSignal.clone().map(|GlobalSignal| GlobalSignal.WhileMachineSignal);

                let WhileMachineStatus = GlobalSignal.WhileMachineSignal.clone();
                match WhileMachineStatus {
                    MachineStatus::MachineUnFinish => {
                        //println!("Should be there!");
                        self.MachineTrigger = true;

                        //保存线性循环内直到当前Node的Trigger状态，以保证
                        //- 当Machine所有节点为false时，正常退出Machine
                        //- 当Machine所有节点为false且用户没有发送MachineFinish信息
                        //  防止WhileMachine会因为“不再存活Node”而死锁
                        //关于BoolPool
                        //- 如果有任何线性顺序的Node中途发送了MachineFinish信息
                        //  此时Machine将直接退出，不会在BoolPool存储毫无必要的Bool状态
                        //- BoolPool生命周期持续至For线性循环结束而被初始化（自动清空）
                        //  不会保存失效的（来自上一轮的）无必要Bool状态
                        //- Reset与BoolPool逻辑应当保持各自独立
                        //  Reset被确定时，我们不能将所有的Node全False视为“不再有逻辑”，逻辑会被Reset复活
                        //  如果复活仍然没有导致任何Node启动逻辑，那就让这个机器空转一次，随即进入BoolPool路径
                        //  或许Reset也可能导致了死锁，跳过了BoolPool的预防机制
                        //  实际来讲，在你使用Reset时，BoolPool所防御的非法状态，被Reset的承诺保证是合法的中途状态
                        //  我们对此无能为力（这不是一个缺陷），除非有新的思路证明Reset的所需要预防的非法状态

                        BoolPool.push(CurrentNode.Trigger);
                    }
                    MachineStatus::MachineFinish => {
                        self.MachineTrigger = false;

                        //如果某个Node中需要中途关闭WhileMachine
                        //通过break保证退出for循环
                        break;
                    }
                };

            };//Table遍寻至末尾的WhileNode

            if ResetNodeNamePool.is_empty() != true {
                for NodeName in ResetNodeNamePool {
                    let NodePool = self.WhileTable.QueryWhileNode_FromName(NodeName);

                    //Panic：
                    //没有办法寻找到任一个潜在重启的Node，且我们不知道用户期待的处理方式
                    //用户应该知道自己的错误
                    for NodeIndex in NodePool.expect("Panic: Not exist node call as NodeName") {
                        self.WhileTable.InnerVecTable[NodeIndex].TurnOn();
                    }
                }
                
            } else {
                for CurrentNodeBool in &BoolPool {
                    if *CurrentNodeBool == true {
                        //只要存在一个Node为True，Machine就可以开启
                        self.MachineTrigger = true;
                        break
                    } else {
                        self.MachineTrigger = false;
                    }
                }
            }

        }; //WhileMachine生命结束

    }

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
    fn InitWhileTable() -> WhileTable {
        WhileTable {
            InnerVecTable:vec![],
        }
    }

    pub fn AddSingleWhileNode<F>(&mut self, 
        Trigger: bool, 
        FunctionName: String, 
        mut NodeClosures: F
    )
    where
        F: FnMut() + 'static,
    {
        let Node: WhileNode = WhileNode {
            Trigger: true,
            NodeClosures: WhileFunction {
                FunctionName,
                //ClosuresStatus: WhileStatus::NodeUnFinish,
                NodeClosures: Box::new(NodeClosures),
            },
        };

        self.InnerVecTable.push(Node);

    }

    pub fn InsertWhileNode(&mut self, 
        Index: usize, 
        WhileNode: WhileNode
    ) {
        if Index <= self.InnerVecTable.len() {
            self.InnerVecTable.insert(Index, WhileNode)
        } else {
            self.InnerVecTable.insert(self.InnerVecTable.len(), WhileNode)
        }
    }

    pub fn PushWhileNode(&mut self, WhileNode: WhileNode) {
        self.InnerVecTable.push(WhileNode)
    }

    pub fn RemoveWhileNode(&mut self, Index: usize) 
    {
        if Index <= self.InnerVecTable.len() {
            self.InnerVecTable.remove(Index);
        } else {
            self.InnerVecTable.remove(self.InnerVecTable.len());
        }
        
    }

    //应该输出Option<Vec<usize>>，其中usize是Node在Vec内的下标
    pub fn QueryWhileNode_FromName(&self, FunctionName:String) -> Option<Vec<usize>>{
        let mut QueryVector: Vec<usize> = vec!();
        let mut NodeUid: usize = 0;

        for CurrentNode in &self.InnerVecTable {    
            if CurrentNode.NodeClosures.FunctionName == FunctionName {
                QueryVector.push(NodeUid);
            }

            NodeUid += 1;
        }

        if QueryVector.is_empty() != true {
            Some(QueryVector)
        } else {
            None
        }
    }
    pub fn CleanWhileTable(&mut self) {
        self.InnerVecTable.clear()
    }

    pub fn CheckWhileTable_EmptyStatus(&self) -> bool{
        self.InnerVecTable.is_empty()
    }

    pub fn CheckWhileTable_Length(&self) -> usize {
        self.InnerVecTable.len()
    }
}

impl WhileNode {
    pub fn InitWhileNode<F>(
        Trigger: bool,
        FunctionName: String,
        mut NodeClosures: F
    ) -> WhileNode
    where
        F: FnMut() + 'static, 
    {
        WhileNode {
            Trigger,
            NodeClosures: WhileFunction {
                FunctionName,
                //ClosuresStatus:WhileStatus::NodeUnFinish,
                NodeClosures: Box::new(NodeClosures),
            }
        }
    }

    pub fn RunClosures(&mut self) {
        (self.NodeClosures.NodeClosures)()
    }

    pub fn WhileNodeRename(&mut self, FunctionName: String) {
        self.NodeClosures.FunctionName = FunctionName;
    }
    
    fn CheckTrigger(&self) -> bool {
        self.Trigger.clone()
    }

    fn TurnOn(&mut self) {
        self.Trigger = true;
    }

    fn TurnOff(&mut self) {
        self.Trigger = false;
    }

}

impl WhileMachineSender<ChannelSignal> {

    ///向WhileMachine域发送信号  
    /// - Node：Done
    /// - Machine：Done
    pub fn Send_AllDone(&self) 
    {
        let GlobalSignal: ChannelSignal = ChannelSignal {
            ResetSignal: ResetNodeTrigger::None,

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
            ResetSignal: ResetNodeTrigger::None,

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
            ResetSignal: ResetNodeTrigger::None,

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
            ResetSignal: ResetNodeTrigger::None,

            WhileNodeSignal: WhileStatus::NodeUnFinish,
            WhileMachineSignal: MachineStatus::MachineFinish,
        };

        self.InnerSender.send(GlobalSignal);
    }


    ///向WhileMachine域发送信号  
    /// - Node：Done，以退出节点循环  
    /// - Machine：NotDone  
    /// - ResetNodeTrigger：Reset(NodeName:String)  
    pub fn Send_ResetNode(&self, NodeName: String) {
        let GlobalSignal: ChannelSignal = ChannelSignal {
            ResetSignal: ResetNodeTrigger::Reset(NodeName),

            WhileNodeSignal: WhileStatus::NodeFinish,
            WhileMachineSignal: MachineStatus::MachineUnFinish,
        };

        self.InnerSender.send(GlobalSignal);
    }
}

impl WhileMachineReceiver<ChannelSignal> {
    fn Buffer_ReceiveAllSignal(&mut self) {
        let mut ReceiverTrigger: bool = true;

        while ReceiverTrigger == true {
            let GlobalSignal = self.InnerReceiver.try_recv();

            match GlobalSignal {
                Err(_) => {
                    ReceiverTrigger = false;
                }
                Ok(ChannelSignal) => {
                    self.ReceiverBuffer.push(ChannelSignal);
                }
            }
        }

    }

    fn Receive_Last(&mut self) -> ChannelSignal{
        self.Buffer_ReceiveAllSignal();

        let LastSignal = self.ReceiverBuffer.pop();

        //清空Buffer的信号队列，因为我们只检测CurrentNode所发送的信号
        self.ReceiverBuffer.clear();

        //Panic：
        //用户没有发送任何活跃信号，且我们不知道用户期待的处理方式
        //不应该默认为NotDone，然后静默错误
        LastSignal.expect("Panic: No Signal Receive")
    }

    fn Buffer_Clean(&mut self) {
        self.ReceiverBuffer.clear()
    }
}

///WhileMachineUnit是一种契约，以规定WhileMachine概念中的创建情况  
/// - 目前而言，它仅有一个共同约定函数：InitUnit()，用以初始化对应类型单位的Self  
///   - 在InitUnit()的契约中，你需要保证它是无参的。在函数内封装默认参数，或者Unit本身不需要参数  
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

impl WhileMachineUnit for WhileNode {
    fn InitUnit() -> WhileNode {
        let FunctionName: String = "NodeName".to_string();
        let Trigger:bool = true;
        let NodeClosures = move || {
            println!("HelloWorld!")
        };

        WhileNode::InitWhileNode(Trigger,
            FunctionName,
            NodeClosures,
        )
    }
}