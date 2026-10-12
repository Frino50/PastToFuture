package Game.System.Battle
{
   import Game.System.StatDef.*;
   import flash.events.MouseEvent;
   
   public class BattleControlPlayer
   {
      
      private var mGF:*;
      
      private var bSys:*;
      
      private var cursorClip:*;
      
      private var cursorType:String = "unit";
      
      private var mHero:*;
      
      private var mUnit1:*;
      
      private var mUnit2:*;
      
      private var mUnit3:*;
      
      private var mUnit4:*;
      
      private var mUnit5:*;
      
      private var mUnit6:*;
      
      private var mSpell1:*;
      
      private var mSpell2:*;
      
      private var mSpell3:*;
      
      private var mSpell4:*;
      
      private var stateControl:String = "battle";
      
      private var mana:int = 0;
      
      private var manaMax:int = 100;
      
      private var manaRegen:int = 1;
      
      private var delayCounter:int = 0;
      
      private var _frame_counter:int = 1;
      
      public function BattleControlPlayer(param1:*, param2:*)
      {
         super();
         this.mGF = param1;
         this.bSys = param2;
      }
      
      public function destroy() : *
      {
         this.removeControl();
         this.bSys = null;
         this.mGF = null;
      }
      
      public function init() : *
      {
         this.mHero = new PlayerUnit(this.mGF,this.bSys,this.bSys.ui.hero,"hero",this.mGF.datMgr.hero_select_id,1);
         this.mUnit1 = new PlayerUnit(this.mGF,this.bSys,this.bSys.ui.unit1,"unit",this.mGF.datMgr.unit_equip1_id,2);
         this.mUnit2 = new PlayerUnit(this.mGF,this.bSys,this.bSys.ui.unit2,"unit",this.mGF.datMgr.unit_equip2_id,3);
         this.mUnit3 = new PlayerUnit(this.mGF,this.bSys,this.bSys.ui.unit3,"unit",this.mGF.datMgr.unit_equip3_id,4);
         this.mUnit4 = new PlayerUnit(this.mGF,this.bSys,this.bSys.ui.unit4,"unit",this.mGF.datMgr.unit_equip4_id,5);
         this.mUnit5 = new PlayerUnit(this.mGF,this.bSys,this.bSys.ui.unit5,"unit",this.mGF.datMgr.unit_equip5_id,6);
         this.mUnit6 = new PlayerUnit(this.mGF,this.bSys,this.bSys.ui.unit6,"unit",this.mGF.datMgr.unit_equip6_id,7);
         this.mSpell1 = new PlayerSpell(this.mGF,this.bSys,this.bSys.ui.spell1);
         this.mSpell2 = new PlayerSpell(this.mGF,this.bSys,this.bSys.ui.spell2);
         this.mSpell3 = new PlayerSpell(this.mGF,this.bSys,this.bSys.ui.spell3);
         this.mSpell4 = new PlayerSpell(this.mGF,this.bSys,this.bSys.ui.spell4);
         this.bSys.ui.mana.val.htmlText = String(0);
         this.bSys.ui.mana.bar.scaleX = 0;
         this.stateControl = "init";
         this.mana = 0;
         this.delayCounter = 24 * 5;
      }
      
      public function removeControl() : *
      {
         this.deSelectAllSpell();
         this.deSelectAllUnit();
         this.removeCursor();
         if(this.mHero)
         {
            this.mHero.destroy();
            this.mHero = null;
         }
         if(this.mUnit1)
         {
            this.mUnit1.destroy();
            this.mUnit1 = null;
         }
         if(this.mUnit2)
         {
            this.mUnit2.destroy();
            this.mUnit2 = null;
         }
         if(this.mUnit3)
         {
            this.mUnit3.destroy();
            this.mUnit3 = null;
         }
         if(this.mUnit4)
         {
            this.mUnit4.destroy();
            this.mUnit4 = null;
         }
         if(this.mUnit5)
         {
            this.mUnit5.destroy();
            this.mUnit5 = null;
         }
         if(this.mUnit6)
         {
            this.mUnit6.destroy();
            this.mUnit6 = null;
         }
         if(this.mSpell1)
         {
            this.mSpell1.destroy();
            this.mSpell1 = null;
         }
         if(this.mSpell2)
         {
            this.mSpell2.destroy();
            this.mSpell2 = null;
         }
         if(this.mSpell3)
         {
            this.mSpell3.destroy();
            this.mSpell3 = null;
         }
         if(this.mSpell4)
         {
            this.mSpell4.destroy();
            this.mSpell4 = null;
         }
      }
      
      public function setStateControl(param1:String) : *
      {
         this.stateControl = param1;
      }
      
      public function setStateControlBattle() : *
      {
         this.stateControl = "battle";
      }
      
      public function getStateControl() : String
      {
         return this.stateControl;
      }
      
      public function getMana() : int
      {
         return this.mana;
      }
      
      public function setMana(param1:int = 0) : *
      {
         this.mana = Math.min(Math.max(this.mana + param1,0),this.manaMax);
      }
      
      public function moveAllMarch() : *
      {
         this.mHero.cmdForceMove(3500);
         this.mUnit1.cmdForceMove(3500);
         this.mUnit2.cmdForceMove(3500);
         this.mUnit3.cmdForceMove(3500);
         this.mUnit4.cmdForceMove(3500);
         this.mUnit5.cmdForceMove(3500);
         this.mUnit6.cmdForceMove(3500);
         trace("all unit Marching ...!!");
      }
      
      public function moveAllMarchSelected() : *
      {
         this.mHero.cmdSelectedMove(3500);
         this.mUnit1.cmdSelectedMove(3500);
         this.mUnit2.cmdSelectedMove(3500);
         this.mUnit3.cmdSelectedMove(3500);
         this.mUnit4.cmdSelectedMove(3500);
         this.mUnit5.cmdSelectedMove(3500);
         this.mUnit6.cmdSelectedMove(3500);
         this.cancelAllSelect();
         trace("all unit Marching ...!!");
      }
      
      public function moveAllRetreat() : *
      {
         this.mHero.cmdForceMove(100);
         this.mUnit1.cmdForceMove(100);
         this.mUnit2.cmdForceMove(100);
         this.mUnit3.cmdForceMove(100);
         this.mUnit4.cmdForceMove(100);
         this.mUnit5.cmdForceMove(100);
         this.mUnit6.cmdForceMove(100);
         trace("all unit Retreat ...!!");
      }
      
      public function moveAllRetreatSelected() : *
      {
         this.mHero.cmdSelectedMove(100);
         this.mUnit1.cmdSelectedMove(100);
         this.mUnit2.cmdSelectedMove(100);
         this.mUnit3.cmdSelectedMove(100);
         this.mUnit4.cmdSelectedMove(100);
         this.mUnit5.cmdSelectedMove(100);
         this.mUnit6.cmdSelectedMove(100);
         this.cancelAllSelect();
         trace("all unit Retreat ...!!");
      }
      
      public function selectAllUnit() : *
      {
         this.cancelAllSelect();
         if(this.mUnit1)
         {
            this.mUnit1.cmdSelect(true);
         }
         if(this.mUnit2)
         {
            this.mUnit2.cmdSelect(true);
         }
         if(this.mUnit3)
         {
            this.mUnit3.cmdSelect(true);
         }
         if(this.mUnit4)
         {
            this.mUnit4.cmdSelect(true);
         }
         if(this.mUnit5)
         {
            this.mUnit5.cmdSelect(true);
         }
         if(this.mUnit6)
         {
            this.mUnit6.cmdSelect(true);
         }
         this.showCursor("unit");
      }
      
      public function selectAllUnitHero() : *
      {
         this.cancelAllSelect();
         if(this.mHero)
         {
            this.mHero.cmdSelect(true);
         }
         if(this.mUnit1)
         {
            this.mUnit1.cmdSelect(true);
         }
         if(this.mUnit2)
         {
            this.mUnit2.cmdSelect(true);
         }
         if(this.mUnit3)
         {
            this.mUnit3.cmdSelect(true);
         }
         if(this.mUnit4)
         {
            this.mUnit4.cmdSelect(true);
         }
         if(this.mUnit5)
         {
            this.mUnit5.cmdSelect(true);
         }
         if(this.mUnit6)
         {
            this.mUnit6.cmdSelect(true);
         }
         this.showCursor("unit");
      }
      
      public function selectGroupUnit(param1:int = 1) : *
      {
         this.cancelAllSelect();
         if(param1 == 1)
         {
            if(this.mHero)
            {
               this.mHero.cmdSelect(true);
               this.mHero.getSpellList();
            }
         }
         else if(param1 == 2)
         {
            if(this.mUnit1)
            {
               this.mUnit1.cmdSelect(true);
               this.mUnit1.getSpellList();
            }
         }
         else if(param1 == 3)
         {
            if(this.mUnit2)
            {
               this.mUnit2.cmdSelect(true);
               this.mUnit2.getSpellList();
            }
         }
         else if(param1 == 4)
         {
            if(this.mUnit3)
            {
               this.mUnit3.cmdSelect(true);
               this.mUnit3.getSpellList();
            }
         }
         else if(param1 == 5)
         {
            if(this.mUnit4)
            {
               this.mUnit4.cmdSelect(true);
               this.mUnit4.getSpellList();
            }
         }
         else if(param1 == 6)
         {
            if(this.mUnit5)
            {
               this.mUnit5.cmdSelect(true);
               this.mUnit5.getSpellList();
            }
         }
         else if(param1 == 7)
         {
            if(this.mUnit6)
            {
               this.mUnit6.cmdSelect(true);
               this.mUnit6.getSpellList();
            }
         }
         this.showCursor("unit");
      }
      
      public function showSpellList(param1:int = 0) : *
      {
         var _loc2_:* = new CharTotalStat(param1);
         _loc2_.unlockAbilityPlayer(this.mGF.datMgr);
         this.mSpell1.cmdSet(_loc2_.unit_spell1_id);
         this.mSpell2.cmdSet(_loc2_.unit_spell2_id);
         this.mSpell3.cmdSet(_loc2_.unit_spell3_id);
         this.mSpell4.cmdSet(_loc2_.unit_spell4_id);
         trace("RETRIVE SPELL:" + "; S1=" + _loc2_.unit_spell1_id + "; S2=" + _loc2_.unit_spell2_id + "; S3=" + _loc2_.unit_spell3_id + "; S4=" + _loc2_.unit_spell4_id);
      }
      
      public function deSelectAllSpell() : *
      {
         if(this.mSpell1)
         {
            this.mSpell1.cmdSelect(false);
         }
         if(this.mSpell2)
         {
            this.mSpell2.cmdSelect(false);
         }
         if(this.mSpell3)
         {
            this.mSpell3.cmdSelect(false);
         }
         if(this.mSpell4)
         {
            this.mSpell4.cmdSelect(false);
         }
      }
      
      public function deSelectAllUnit() : *
      {
         if(this.mHero)
         {
            this.mHero.cmdSelect(false);
         }
         if(this.mUnit1)
         {
            this.mUnit1.cmdSelect(false);
         }
         if(this.mUnit2)
         {
            this.mUnit2.cmdSelect(false);
         }
         if(this.mUnit3)
         {
            this.mUnit3.cmdSelect(false);
         }
         if(this.mUnit4)
         {
            this.mUnit4.cmdSelect(false);
         }
         if(this.mUnit5)
         {
            this.mUnit5.cmdSelect(false);
         }
         if(this.mUnit6)
         {
            this.mUnit6.cmdSelect(false);
         }
      }
      
      public function getLastSelected() : Boolean
      {
         if(this.mHero.isSelected())
         {
            this.showCursor("unit");
            this.mHero.getSpellList();
            return true;
         }
         if(this.mUnit1.isSelected())
         {
            this.showCursor("unit");
            this.mUnit1.getSpellList();
            return true;
         }
         if(this.mUnit2.isSelected())
         {
            this.showCursor("unit");
            this.mUnit2.getSpellList();
            return true;
         }
         if(this.mUnit3.isSelected())
         {
            this.showCursor("unit");
            this.mUnit3.getSpellList();
            return true;
         }
         if(this.mUnit4.isSelected())
         {
            this.showCursor("unit");
            this.mUnit4.getSpellList();
            return true;
         }
         if(this.mUnit5.isSelected())
         {
            this.showCursor("unit");
            this.mUnit5.getSpellList();
            return true;
         }
         if(this.mUnit6.isSelected())
         {
            this.showCursor("unit");
            this.mUnit6.getSpellList();
            return true;
         }
         return false;
      }
      
      public function cancelAllSelect() : *
      {
         this.removeCursor();
         this.deSelectAllSpell();
         this.deSelectAllUnit();
         this.showSpellList(0);
      }
      
      public function showCursor(param1:String = "unit") : *
      {
         this.removeCursor();
         if(this.cursorClip == null)
         {
            this.cursorClip = new cursor_mc();
            this.mGF.contBKMENU.addChild(this.cursorClip);
            this.bSys.ui.areaclick.addEventListener(MouseEvent.CLICK,this.cursorClick,false,0,true);
            this.cursorType = param1;
            this.cursorClip.gotoAndStop(1);
            if(this.cursorType == "spell")
            {
               this.cursorClip.gotoAndStop(2);
            }
            this.cursorClip.disable.visible = false;
         }
      }
      
      public function removeCursor() : *
      {
         if(this.cursorClip)
         {
            this.bSys.ui.areaclick.removeEventListener(MouseEvent.CLICK,this.cursorClick);
            this.mGF.contBKMENU.removeChild(this.cursorClip);
            this.cursorClip = null;
         }
      }
      
      public function updateCursor() : *
      {
         if(this.cursorClip)
         {
            this.cursorClip.x = this.mGF.stageRoot.mouseX;
            this.cursorClip.y = this.bSys.bgMgr.getFloorY(this.cursorClip.x - this.mGF.contSCROLL.x) - 30;
            if(this.bSys.bgMgr.isInsideFog(this.cursorClip.x - this.mGF.contSCROLL.x))
            {
               this.cursorClip.disable.visible = true;
            }
            else
            {
               this.cursorClip.disable.visible = false;
            }
         }
      }
      
      private function cursorClick(param1:MouseEvent) : void
      {
         this.clickEXECUTE();
      }
      
      public function clickEXECUTE() : *
      {
         if(this.cursorClip)
         {
            if(this.cursorClip.disable.visible == true)
            {
               return;
            }
            if(this.cursorType == "unit")
            {
               this.mHero.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.mUnit1.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.mUnit2.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.mUnit3.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.mUnit4.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.mUnit5.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.mUnit6.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.removeCursor();
               this.showSpellList(0);
            }
            if(this.cursorType == "spell")
            {
               this.mSpell1.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.mSpell2.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.mSpell3.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.mSpell4.cmdExecute(this.cursorClip.x - this.mGF.contSCROLL.x);
               this.removeCursor();
               this.deSelectAllSpell();
               this.deSelectAllUnit();
               this.showSpellList(0);
            }
         }
      }
      
      public function update() : *
      {
         var _loc1_:* = undefined;
         var _loc2_:* = undefined;
         if(this.mGF.isPaused)
         {
            return;
         }
         this._frame_counter += 1;
         if(this._frame_counter > 24)
         {
            this._frame_counter = 1;
         }
         if(this.stateControl == "init")
         {
            if(this.mGF.datMgr.help_battle == 0)
            {
               _loc1_ = new ingame_help_mc();
               _loc1_.init(this.mGF,this.bSys);
               this.mGF.datMgr.help_battle = 1;
            }
            else
            {
               this.stateControl = "battle";
            }
         }
         else if(this.stateControl == "battle")
         {
            this.updateCursor();
            if(this._frame_counter % 24 == 0)
            {
               this.mana = Math.min(this.mana + this.manaRegen,this.manaMax);
               this.bSys.ui.mana.val.htmlText = String(this.mana);
               this.bSys.ui.mana.bar.scaleX = this.mana / this.manaMax;
            }
            if(this.mHero)
            {
               if(this.mHero.isHeroKOED())
               {
                  this.removeControl();
                  this.stateControl = "end";
                  this.bSys.battle_result = "lose";
                  trace("HERO KILLED !!!!");
               }
            }
            if(this.bSys.battle_boss_kill > 0)
            {
               this.removeControl();
               this.stateControl = "end";
               this.bSys.battle_result = "win";
               trace("BOSS DEFEATED !!");
            }
            if(this.bSys.battle_time >= 0)
            {
               this.bSys.battle_time = Math.max(this.bSys.battle_time - 1,0);
               if(this.bSys.battle_time <= 0)
               {
                  this.removeControl();
                  this.stateControl = "end";
                  this.bSys.battle_result = "win";
                  trace("TIME OUT !!");
               }
            }
         }
         else if(this.stateControl == "end")
         {
            this.delayCounter = Math.max(this.delayCounter - 1,0);
            if(this.delayCounter <= 0)
            {
               if(this.bSys.battle_result == "win")
               {
                  _loc2_ = new clear_mc();
               }
               else
               {
                  _loc2_ = new defeat_mc();
               }
               _loc2_.init(this.mGF);
               this.delayCounter = 24 * 5;
               this.stateControl = "result";
            }
         }
         else if(this.stateControl == "result")
         {
            this.delayCounter = Math.max(this.delayCounter - 1,0);
            if(this.delayCounter <= 0)
            {
               this.bSys.showBattleResult();
               this.stateControl = "";
            }
         }
      }
   }
}

