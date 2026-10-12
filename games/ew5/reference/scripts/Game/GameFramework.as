package Game
{
   import Game.Manager.*;
   import Game.Manager.KeyControl.*;
   import flash.display.Sprite;
   
   public class GameFramework
   {
      
      public var isPaused:Boolean = false;
      
      public var keyMgr:*;
      
      public var datMgr:*;
      
      public var soundMgr:*;
      
      public var hostMgr:*;
      
      public var utilMgr:*;
      
      public var effectMgr:*;
      
      public var stageRoot:*;
      
      public var contBSCREEN:Sprite;
      
      public var contSCROLLS:Sprite;
      
      public var contSCROLLZ:Sprite;
      
      public var contSCROLL:Sprite;
      
      public var contBG:Sprite;
      
      public var contBLOODSPLAT:Sprite;
      
      public var contUNIT:Sprite;
      
      public var contEFFECT:Sprite;
      
      public var contINFO:Sprite;
      
      public var contFOG:Sprite;
      
      public var contFILTER:Sprite;
      
      public var contBKMENU:Sprite;
      
      public var contMENU:Sprite;
      
      public var contMENU2:Sprite;
      
      public var stageWidth:int = 700;
      
      public var stageHeight:int = 525;
      
      public var frameSkip:int = 1;
      
      public function GameFramework()
      {
         super();
      }
      
      public function initialise(param1:*) : *
      {
         this.stageRoot = param1;
         this.contBSCREEN = new Sprite();
         this.stageRoot.addChild(this.contBSCREEN);
         this.contSCROLLS = new Sprite();
         this.stageRoot.addChild(this.contSCROLLS);
         this.contSCROLLZ = new Sprite();
         this.contSCROLLS.addChild(this.contSCROLLZ);
         this.contSCROLL = new Sprite();
         this.contSCROLLZ.addChild(this.contSCROLL);
         this.contBG = new Sprite();
         this.contSCROLL.addChild(this.contBG);
         this.contBLOODSPLAT = new Sprite();
         this.contSCROLL.addChild(this.contBLOODSPLAT);
         this.contUNIT = new Sprite();
         this.contSCROLL.addChild(this.contUNIT);
         this.contEFFECT = new Sprite();
         this.contSCROLL.addChild(this.contEFFECT);
         this.contINFO = new Sprite();
         this.contSCROLL.addChild(this.contINFO);
         this.contFOG = new Sprite();
         this.contSCROLL.addChild(this.contFOG);
         this.contFILTER = new Sprite();
         this.stageRoot.addChild(this.contFILTER);
         this.contBKMENU = new Sprite();
         this.stageRoot.addChild(this.contBKMENU);
         this.contMENU = new Sprite();
         this.stageRoot.addChild(this.contMENU);
         this.contMENU2 = new Sprite();
         this.stageRoot.addChild(this.contMENU2);
         this.keyMgr = new KeyInputManager(this.stageRoot);
         this.datMgr = new DataManager();
         this.hostMgr = new HostManager(this.stageRoot);
         this.soundMgr = new SoundManager(this.datMgr);
         this.utilMgr = new UtilityManager(this);
         this.effectMgr = new EffectManager(this);
      }
      
      public function destroyObjectInContainer(param1:*) : *
      {
         var _loc2_:int = int(param1.numChildren);
         var _loc3_:Array = new Array(_loc2_);
         var _loc4_:int = 0;
         _loc4_ = 0;
         while(_loc4_ < _loc2_)
         {
            _loc3_[_loc4_] = param1.getChildAt(_loc4_);
            _loc4_++;
         }
         _loc4_ = 0;
         while(_loc4_ < _loc2_)
         {
            _loc3_[_loc4_].destroy();
            _loc4_++;
         }
      }
      
      public function getFrameKeep() : int
      {
         var _loc1_:int = 24;
         ++this.frameSkip;
         if(this.frameSkip >= _loc1_)
         {
            this.frameSkip = 0;
         }
         return this.frameSkip;
      }
      
      public function achievementCheck() : *
      {
         var _loc1_:int = int(this.datMgr.achievementUpdate());
         if(_loc1_ == 1)
         {
            this.utilMgr.messagePop("Achievement 1 [Perservering Warrior] Unlocked!");
         }
         if(_loc1_ == 2)
         {
            this.utilMgr.messagePop("Achievement 2 [Ruler of the Worlds] Unlocked!");
         }
         if(_loc1_ == 3)
         {
            this.utilMgr.messagePop("Achievement 3 [Complete Conquest] Unlocked!");
         }
         if(_loc1_ == 4)
         {
            this.utilMgr.messagePop("Achievement 4 [Glorious Achievement] Unlocked!");
         }
         if(_loc1_ == 5)
         {
            this.utilMgr.messagePop("Achievement 5 [The Doombringer] Unlocked!");
         }
         if(_loc1_ == 6)
         {
            this.utilMgr.messagePop("Achievement 6 [Living Deity] Unlocked!");
         }
         if(_loc1_ == 7)
         {
            this.utilMgr.messagePop("Achievement 7 [Master of the Wilds] Unlocked!");
         }
         if(_loc1_ == 8)
         {
            this.utilMgr.messagePop("Achievement 8 [The Ultimate Foe] Unlocked!");
         }
         if(_loc1_ == 9)
         {
            this.utilMgr.messagePop("Achievement 9 [Inspiring Hero] Unlocked!");
         }
         if(_loc1_ == 10)
         {
            this.utilMgr.messagePop("Achievement 10 [Absolute Tyrant] Unlocked!");
         }
      }
      
      public function submitKongAPI() : *
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         var _loc3_:int = 0;
         var _loc4_:int = 0;
         if(this.hostMgr.kongAPI)
         {
            _loc1_ = int(this.datMgr.total_kill);
            _loc2_ = int(this.datMgr.stat_total_battle);
            _loc3_ = this.datMgr.getStageNormalClear() + this.datMgr.getStageExtraClear() + this.datMgr.getStageTrialClear();
            _loc4_ = int(this.datMgr.getTotalUnitUnlock());
            this.hostMgr.kongAPI.submitData("TOTAL_KILL",_loc1_);
            this.hostMgr.kongAPI.submitData("TOTAL_BATTLE_WIN",_loc2_);
            this.hostMgr.kongAPI.submitData("TOTAL_STAGE_CLEAR",_loc3_);
            this.hostMgr.kongAPI.submitData("TOTAL_UNIT_UNLOCK",_loc4_);
         }
      }
      
      public function requestSave() : *
      {
         this.datMgr.saveData();
         this.submitKongAPI();
      }
   }
}

