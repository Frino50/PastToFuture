package Game.System.Battle
{
   import Game.System.Background.*;
   import Game.System.GameObject.*;
   
   public class BattleSystem
   {
      
      private var mGF:*;
      
      public var ui:*;
      
      public var mission:*;
      
      public var bgMgr:*;
      
      public var charMgr:*;
      
      public var spellMgr:*;
      
      public var playerMgr:*;
      
      public var enemyMgr:*;
      
      public var x_fog:int = 0;
      
      public var x_area_width:int = 3000;
      
      public var quit:Boolean = false;
      
      public var battle_stage:int = 0;
      
      public var battle_time:int = -1;
      
      public var battle_boss_kill:int = 0;
      
      public var battle_result:String = "lose";
      
      public var battle_enemy_kill:int = 0;
      
      public var battle_exp_reward:int = 0;
      
      public var battle_unit_reward:String = "";
      
      public var battle_item_reward:String = "";
      
      private var _frame_number_generate:int = 0;
      
      public function BattleSystem(param1:*, param2:*)
      {
         super();
         this.mGF = param1;
         this.ui = param2;
         this.quit = false;
      }
      
      public function destroy() : *
      {
         this.mGF.stageRoot.stage.frameRate = 24;
         this.mGF.stageRoot.stage.quality = "high";
         if(this.mission)
         {
            this.mission.destroy();
            this.mission = null;
         }
         if(this.playerMgr)
         {
            this.playerMgr.destroy();
            this.playerMgr = null;
         }
         if(this.enemyMgr)
         {
            this.enemyMgr.destroy();
            this.enemyMgr = null;
         }
         if(this.spellMgr)
         {
            this.spellMgr.destroy();
            this.spellMgr = null;
         }
         if(this.charMgr)
         {
            this.charMgr.destroy();
            this.charMgr = null;
         }
         if(this.bgMgr)
         {
            this.bgMgr.destroy();
            this.bgMgr = null;
         }
         this.mGF.effectMgr.clear();
         this.ui = null;
         this.mGF = null;
      }
      
      public function init(param1:int = 1) : *
      {
         this.battle_stage = param1;
         this.bgMgr = new BackgroundMgr(this.mGF,this);
         this.bgMgr.init();
         this.charMgr = new CharacterMgr(this.mGF,this);
         this.charMgr.init();
         this.spellMgr = new SpellMgr(this.mGF,this);
         this.spellMgr.init();
         this.playerMgr = new BattleControlPlayer(this.mGF,this);
         this.playerMgr.init();
         this.enemyMgr = new BattleControlEnemy(this.mGF,this);
         this.enemyMgr.init();
         this.mGF.isPaused = false;
      }
      
      public function showBattleMenu() : *
      {
         var _loc1_:* = new battle_menu_mc();
         _loc1_.init(this.mGF,this);
      }
      
      public function showBattleResult() : *
      {
         var _loc1_:* = new battle_result_mc();
         _loc1_.init(this.mGF,this);
      }
      
      public function getFrameNumberGenerator() : int
      {
         ++this._frame_number_generate;
         if(this._frame_number_generate >= 12)
         {
            this._frame_number_generate = 0;
         }
         return this._frame_number_generate;
      }
      
      public function update() : *
      {
         if(this.mGF.keyMgr.getKeyPress().KEY_ESC)
         {
            this.playerMgr.cancelAllSelect();
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_X)
         {
            this.playerMgr.moveAllMarch();
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_Z)
         {
            this.playerMgr.moveAllRetreat();
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_C)
         {
            this.playerMgr.selectAllUnit();
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_V)
         {
            this.playerMgr.selectAllUnitHero();
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_B)
         {
            this.playerMgr.moveAllRetreatSelected();
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_N)
         {
            this.playerMgr.moveAllMarchSelected();
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_SPACE)
         {
            this.playerMgr.clickEXECUTE();
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_P)
         {
            if(this.mGF.isPaused == false)
            {
               this.showBattleMenu();
            }
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_1)
         {
            this.playerMgr.selectGroupUnit(1);
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_2)
         {
            this.playerMgr.selectGroupUnit(2);
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_3)
         {
            this.playerMgr.selectGroupUnit(3);
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_4)
         {
            this.playerMgr.selectGroupUnit(4);
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_5)
         {
            this.playerMgr.selectGroupUnit(5);
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_6)
         {
            this.playerMgr.selectGroupUnit(6);
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_7)
         {
            this.playerMgr.selectGroupUnit(7);
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_M)
         {
            if(this.mGF.stageRoot.stage.frameRate == 24)
            {
               this.mGF.stageRoot.stage.frameRate = 24 * 4;
               this.mGF.stageRoot.stage.quality = "low";
            }
            else
            {
               this.mGF.stageRoot.stage.frameRate = 24;
               this.mGF.stageRoot.stage.quality = "high";
            }
         }
         if(this.mGF.keyMgr.getKeyPress().KEY_S)
         {
            this.playerMgr.selectGroupUnit(1);
            this.playerMgr.moveAllRetreatSelected();
         }
         if(this.bgMgr)
         {
            this.bgMgr.update();
         }
         if(this.charMgr)
         {
            this.charMgr.update();
         }
         if(this.spellMgr)
         {
            this.spellMgr.update();
         }
         if(this.playerMgr)
         {
            this.playerMgr.update();
         }
         if(this.enemyMgr)
         {
            this.enemyMgr.update();
         }
      }
   }
}

